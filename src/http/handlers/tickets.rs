use laravel::auth::Authenticated;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::TriageTicket;
use crate::models::{Ticket, TicketPolicy, User};

#[laravel::input(fills = Ticket)]
#[validate(authenticated)]
pub struct StoreTicket {
    #[validate(required, max_length(160))]
    pub subject: String,
    #[validate(required, max_length(4000))]
    pub body: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTicket>,
) -> laravel::Result<impl IntoResponse> {
    let ticket = create!(Ticket {
        user_id: user.id,
        ..input
    })
    .await?;

    TriageTicket { ticket: ticket.clone() }.dispatch().await?;

    Ok((StatusCode::CREATED, Json(ticket)))
}

pub async fn show(Authenticated(user): Authenticated<User>, ticket: Ticket) -> laravel::Result<Json<Ticket>> {
    user.authorize(TicketPolicy::view, &ticket).await?;

    Ok(Json(ticket))
}
