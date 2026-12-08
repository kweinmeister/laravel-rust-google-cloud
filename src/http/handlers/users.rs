use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct RegisterUser {
    #[validate(required, max_length(120))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password)]
    pub password: Password,
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<RegisterUser>) -> laravel::Result<impl IntoResponse> {
    let user = create!(User { ..input }).await?;

    auth.login(&user).await?;

    Ok((StatusCode::CREATED, Json(user)))
}
