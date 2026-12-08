use std::sync::Arc;

use app::jobs::TriageTicket;
use app::models::{Ticket, TicketCategory, TicketPriority, TicketStatus};
use app::services::triage::parse_decision;
use app::services::{TicketTriager, TriageDecision, TriageError};
use async_trait::async_trait;
use laravel::testing::prelude::*;

enum FakeOutcome {
    Payload(String),
    ProviderError(String),
}

struct FakeTriager {
    outcome: FakeOutcome,
}

impl FakeTriager {
    fn returning(payload: impl Into<String>) -> Arc<dyn TicketTriager> {
        Arc::new(Self {
            outcome: FakeOutcome::Payload(payload.into()),
        })
    }

    fn failing(message: impl Into<String>) -> Arc<dyn TicketTriager> {
        Arc::new(Self {
            outcome: FakeOutcome::ProviderError(message.into()),
        })
    }
}

#[async_trait]
impl TicketTriager for FakeTriager {
    async fn triage(&self, _subject: &str, _body: &str) -> Result<TriageDecision, TriageError> {
        match &self.outcome {
            FakeOutcome::Payload(payload) => Ok(parse_decision(payload)?),
            FakeOutcome::ProviderError(message) => Err(TriageError::Provider(laravel::Error::msg(message.clone()))),
        }
    }
}

#[laravel::test]
async fn triage_job_updates_ticket_from_valid_gemini_json(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    app.swap_as::<dyn TicketTriager>(FakeTriager::returning(
        r#"{"priority":"urgent","category":"account","summary":"Member cannot freeze their plan while traveling."}"#,
    ));

    app.job(TriageTicket { ticket: ticket.clone() })
        .await
        .assert_succeeded();

    let updated = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(updated.status, TicketStatus::Triaged);
    assert_eq!(updated.priority, Some(TicketPriority::Urgent));
    assert_eq!(updated.category, Some(TicketCategory::Account));
    assert_eq!(
        updated.summary.as_deref(),
        Some("Member cannot freeze their plan while traveling.")
    );

    Ok(())
}

#[laravel::test]
async fn triage_job_routes_hallucinated_enum_values_to_needs_review(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    app.swap_as::<dyn TicketTriager>(FakeTriager::returning(
        r#"{"priority":"super_duper_urgent","category":"security","summary":"Invalid enum test."}"#,
    ));

    app.job(TriageTicket { ticket: ticket.clone() })
        .await
        .assert_succeeded();

    let updated = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(updated.status, TicketStatus::NeedsReview);
    assert_eq!(updated.priority, None);
    assert_eq!(updated.category, None);

    Ok(())
}

#[laravel::test]
async fn triage_job_fails_on_provider_error_and_leaves_ticket_pending(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    app.swap_as::<dyn TicketTriager>(FakeTriager::failing("transient upstream 503"));

    app.job(TriageTicket { ticket: ticket.clone() }).await.assert_failed();

    let unchanged = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(unchanged.status, TicketStatus::Pending);
    assert_eq!(unchanged.priority, None);
    assert_eq!(unchanged.category, None);

    Ok(())
}

#[laravel::test]
async fn triage_job_failed_hook_routes_ticket_to_needs_review(_app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    TriageTicket { ticket: ticket.clone() }
        .failed(&laravel::Error::msg("exhausted retries"))
        .await?;

    let updated = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(updated.status, TicketStatus::NeedsReview);
    assert_eq!(updated.priority, None);
    assert_eq!(updated.category, None);

    Ok(())
}

#[laravel::test]
async fn triage_job_skips_already_triaged_tickets(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory()
        .state(|t, _| {
            t.status(TicketStatus::Triaged)
                .priority(TicketPriority::Low)
                .category(TicketCategory::FeatureRequest)
                .summary("Already triaged.")
        })
        .create()
        .await?;

    app.swap_as::<dyn TicketTriager>(FakeTriager::failing("should not be called for non-pending tickets"));

    app.job(TriageTicket { ticket: ticket.clone() })
        .await
        .assert_succeeded();

    let unchanged = Ticket::find_or_fail(ticket.id).await?;
    assert_eq!(unchanged.status, TicketStatus::Triaged);
    assert_eq!(unchanged.priority, Some(TicketPriority::Low));
    assert_eq!(unchanged.category, Some(TicketCategory::FeatureRequest));
    assert_eq!(unchanged.summary.as_deref(), Some("Already triaged."));

    Ok(())
}

#[laravel::test]
#[ignore = "Calls live Gemini platform via ADC; run with `cargo test --test triage_ticket_job -- --ignored --nocapture`"]
async fn triage_job_calls_live_gemini_platform(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory()
        .state(|t, _| {
            t.subject("Smartwatch stopped syncing workouts after update").body(
                "Since the latest app update, none of my runs or rides from the past week have synced from my watch.",
            )
        })
        .create()
        .await?;

    app.job(TriageTicket { ticket: ticket.clone() })
        .await
        .assert_succeeded();

    let updated = Ticket::find_or_fail(ticket.id).await?;
    println!(
        "Live Gemini platform triage result => status={:?}, priority={:?}, category={:?}, summary={:?}",
        updated.status, updated.priority, updated.category, updated.summary
    );

    assert_eq!(updated.status, TicketStatus::Triaged);
    assert!(updated.priority.is_some());
    assert!(updated.category.is_some());
    assert!(updated.summary.is_some());

    Ok(())
}
