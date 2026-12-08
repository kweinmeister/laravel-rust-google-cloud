use app::http::handlers::tickets;
use app::jobs::TriageTicket;
use app::models::{Ticket, TicketStatus, User};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_submit_tickets(app: Application) -> laravel::Result<()> {
    app.post(route!(tickets::store)?)
        .json(json!({
            "subject": "Cannot sign in",
            "body": "Password reset link expired immediately."
        }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn submitting_a_ticket_requires_subject_and_body(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(tickets::store)?)
        .acting_as(&user)
        .json(json!({
            "subject": "",
            "body": ""
        }))
        .await
        .assert_invalid(&["subject", "body"]);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_create_pending_tickets_without_mass_assignment(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    let response = app
        .post(route!(tickets::store)?)
        .acting_as(&user)
        .json(json!({
            "subject": "Workouts not syncing from my watch",
            "body": "My last three runs never showed up in the app.",
            "status": "triaged",
            "priority": "urgent"
        }))
        .await;
    response.assert_created();

    let created: serde_json::Value = response.json();
    let ticket_id = created["id"].as_i64().expect("ticket id in response");

    let saved = Ticket::find_or_fail(ticket_id).await?;
    assert_eq!(saved.user_id, user.id);
    assert_eq!(saved.status, TicketStatus::Pending);
    assert_eq!(saved.priority, None);
    assert_eq!(saved.category, None);

    queue.assert_pushed_where::<TriageTicket>(|job| job.ticket.id == ticket_id);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_view_tickets(app: Application) -> laravel::Result<()> {
    let ticket = Ticket::factory().create().await?;

    app.get(route!(tickets::show, &ticket)?)
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn owners_can_view_their_ticket(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let ticket = Ticket::factory().for_(Ticket::user, &owner).create().await?;

    app.get(route!(tickets::show, &ticket)?)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json(json!({
            "id": ticket.id,
            "subject": ticket.subject,
            "status": "pending",
        }));

    Ok(())
}

#[laravel::test]
async fn users_cannot_view_another_users_ticket(app: Application) -> laravel::Result<()> {
    let other = User::factory().create().await?;
    let ticket = Ticket::factory().create().await?;

    app.get(route!(tickets::show, &ticket)?)
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}
