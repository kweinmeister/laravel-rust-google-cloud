use laravel::container::Inject;
use laravel::model::update;
use laravel::queue::{Queueable, job};
use tracing::{error, warn};

use crate::models::{Ticket, TicketStatus};
use crate::services::{TicketTriager, TriageError};

#[derive(Debug, Queueable)]
pub struct TriageTicket {
    pub ticket: Ticket,
}

#[job(
    name = "tickets.triage",
    tries = 3,
    backoff = [10.seconds(), 1.minutes()],
    timeout = 60.seconds(),
)]
impl TriageTicket {
    pub async fn handle(mut self, triager: Inject<dyn TicketTriager>) -> laravel::Result<()> {
        if self.ticket.status != TicketStatus::Pending {
            return Ok(());
        }

        match triager.triage(&self.ticket.subject, &self.ticket.body).await {
            Ok(decision) => {
                update!(self.ticket {
                    status: TicketStatus::Triaged,
                    priority: decision.priority,
                    category: decision.category,
                    summary: decision.summary,
                })
                .await?;
            }
            Err(TriageError::InvalidOutput(err)) => {
                warn!(
                    ticket_id = self.ticket.id,
                    error = %err,
                    "Model returned invalid triage JSON; routing ticket to manual review"
                );
                self.route_to_review().await?;
            }
            Err(TriageError::Provider(err)) => return Err(err),
        }

        Ok(())
    }

    pub async fn failed(mut self, err: &laravel::Error) -> laravel::Result<()> {
        error!(
            ticket_id = self.ticket.id,
            error = %err,
            "Triage job exhausted retries; routing ticket to manual review"
        );
        self.route_to_review().await
    }

    async fn route_to_review(&mut self) -> laravel::Result<()> {
        update!(self.ticket {
            status: TicketStatus::NeedsReview,
        })
        .await?;

        Ok(())
    }
}
