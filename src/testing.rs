use std::path::Path;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    let mut builder = crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("FEATURE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database();

    if !has_google_cloud_project() {
        builder = builder.with_env("GOOGLE_CLOUD_PROJECT", "test-project");
    }

    builder
}

fn has_google_cloud_project() -> bool {
    if std::env::var("GOOGLE_CLOUD_PROJECT").is_ok_and(|value| !value.trim().is_empty()) {
        return true;
    }

    [".env.testing", ".env"].iter().any(|file| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
        std::fs::read_to_string(path).is_ok_and(|contents| {
            contents.lines().any(|line| {
                line.trim()
                    .strip_prefix("GOOGLE_CLOUD_PROJECT=")
                    .is_some_and(|value| !value.trim().trim_matches('"').is_empty())
            })
        })
    })
}
