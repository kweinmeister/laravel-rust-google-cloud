use laravel::auth::Authenticate;
use laravel::cookie::EncryptCookies;
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::http::handlers::{tickets, users};

pub fn routes(route: &mut Router) {
    route
        .middleware((
            EncryptCookies::default(),
            StartSession,
            PreventRequestForgery::default(),
        ))
        .group(|route| {
            route
                .post("/register", users::store)
                .middleware(Throttle::per_minute(10).bucket("register"));
            route.middleware(Authenticate).group(|route| {
                route
                    .post("/tickets", tickets::store)
                    .middleware(Throttle::per_minute(30).bucket("tickets"));
                route.get("/tickets/{ticket}", tickets::show);
            });
        });
}
