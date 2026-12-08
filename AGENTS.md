# Laravel for Rust Application

This is an API-only Laravel for Rust application that triages support tickets asynchronously using Google Cloud Gemini (`google-cloud-aiplatform-v1`).

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and proxy middleware.
- `src/routes/api.rs` — API route definitions (cookie encryption, session, CSRF, auth, and throttling).
- `src/http/handlers/` — Resource-oriented request handlers (`tickets`, `users`).
- `src/models/` — Database models, policies, and factories (`Ticket`, `TicketPolicy`, `User`).
- `src/jobs/` — Queued background jobs (`TriageTicket`).
- `src/services/` — External service integrations (`TicketTriager`, `GeminiTriager`).
- `src/config/` — Application configuration structs (`database`, `cors`, `services::GeminiConfig`).
- `database/migrations/` — Forward-only schema migrations.
- `tests/` — HTTP feature tests and direct job tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test --test tickets`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets --all-features --locked -- -D warnings`
- Format Rust: `cargo fmt`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Keep a model's policy and factory in the same file as the model, and keep configuration structs under `src/config/`.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`).
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection. Use comments sparingly—only for a non-obvious _why_, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `app.swap_as`), and test jobs directly in their own test files.
