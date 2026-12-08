---
trigger: always_on
description: Enforce official Google Cloud Rust SDK, ADC, Laravel Rust input validation, and cargo verification.
---

# Google Cloud and Laravel Rust

- Always use the official `google-cloud-aiplatform-v1` crate (`googleapis/google-cloud-rust`) with `default-features = false` and `features = ["default-rustls-provider", "prediction-service"]`. Do not introduce unofficial community Google Cloud crates.
- Authenticate to Google Cloud exclusively via Application Default Credentials (ADC). Never hardcode API keys or commit service account JSON keyfiles.
- Use Laravel Rust's `#[laravel::input(fills = ...)]` with explicit authorization (`#[validate(authenticated)]` or a custom `authorize` hook) on every mutating endpoint. Reserve `#[validate(anyone)]` for intentionally public guest endpoints such as registration, and keep those behind a throttle.
- Validate all LLM outputs at the type boundary by deserializing structured JSON into strongly typed Rust enums before writing to the database.
- After every code change, run `cargo check` and targeted `#[laravel::test]` tests (e.g., `cargo test --test tickets`) until green before widening to the full suite.
