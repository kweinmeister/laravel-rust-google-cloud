use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Pending,
    Triaged,
    NeedsReview,
}

#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl TicketPriority {
    pub const ALL: &[Self] = &[Self::Low, Self::Medium, Self::High, Self::Urgent];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }
}

#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TicketCategory {
    Billing,
    Bug,
    Security,
    FeatureRequest,
    Account,
}

impl TicketCategory {
    pub const ALL: &[Self] = &[
        Self::Billing,
        Self::Bug,
        Self::Security,
        Self::FeatureRequest,
        Self::Account,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Billing => "billing",
            Self::Bug => "bug",
            Self::Security => "security",
            Self::FeatureRequest => "feature_request",
            Self::Account => "account",
        }
    }
}

#[model]
pub struct Ticket {
    pub id: i64,
    pub user_id: i64,
    pub subject: String,
    pub body: String,
    #[default]
    pub status: TicketStatus,
    pub priority: Option<TicketPriority>,
    pub category: Option<TicketCategory>,
    pub summary: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct TicketPolicy;

#[policy]
impl TicketPolicy {
    pub fn view(user: &User, ticket: &Ticket) -> Access {
        if user.id == ticket.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Ticket)]
pub struct TicketFactory;

impl TicketFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Ticket> {
        create!(Ticket {
            user: User::factory(),
            subject: fake.sentence(),
            body: fake.paragraph(),
        })
    }
}
