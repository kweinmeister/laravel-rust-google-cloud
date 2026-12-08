use app::http::handlers::users;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register_and_are_logged_in_without_password_leak(app: Application) -> laravel::Result<()> {
    let response = app
        .post(route!(users::store)?)
        .json(json!({
            "name": "Ada Lovelace",
            "email": "Ada@Example.COM",
            "password": "Correct-Horse-Battery-Staple-99!"
        }))
        .await;
    response.assert_created();

    let body: serde_json::Value = response.json();
    assert_eq!(body["email"], "ada@example.com");
    assert!(body.get("password").is_none());

    let user_id = body["id"].as_i64().expect("user id in response");
    let saved = User::find_or_fail(user_id).await?;
    assert_eq!(saved.email, "ada@example.com");
    response.assert_authenticated_as(&saved);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_duplicate_emails_case_insensitively(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|u, _| u.email("existing@example.com"))
        .create()
        .await?;

    app.post(route!(users::store)?)
        .json(json!({
            "name": "Duplicate User",
            "email": "EXISTING@Example.com",
            "password": "Correct-Horse-Battery-Staple-99!"
        }))
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_weak_passwords(app: Application) -> laravel::Result<()> {
    app.post(route!(users::store)?)
        .json(json!({
            "name": "Weak Password User",
            "email": "weak@example.com",
            "password": "short"
        }))
        .await
        .assert_invalid(&["password"]);

    Ok(())
}
