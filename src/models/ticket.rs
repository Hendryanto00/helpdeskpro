use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{TicketCategory, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TicketPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl TicketPriority {
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Urgent];
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Open,
    Assigned,
    InProgress,
    Pending,
    Resolved,
    Closed,
    Reopened,
}

impl TicketStatus {
    pub const ALL: [Self; 7] = [
        Self::Open,
        Self::Assigned,
        Self::InProgress,
        Self::Pending,
        Self::Resolved,
        Self::Closed,
        Self::Reopened,
    ];
}

#[model]
pub struct Ticket {
    pub id: u64,
    pub ticket_number: String,
    pub requester_id: u64,
    pub assignee_id: Option<u64>,
    pub category_id: u64,
    pub subject: String,
    pub description: String,
    #[default]
    pub priority: TicketPriority,
    #[default]
    pub status: TicketStatus,
    pub resolved_at: Option<Timestamp>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub category: BelongsTo<TicketCategory>,
}

#[model]
pub struct TicketStatusHistory {
    pub id: u64,
    pub ticket_id: u64,
    pub changed_by: Option<u64>,
    pub old_status: Option<TicketStatus>,
    pub new_status: TicketStatus,
    pub note: Option<String>,
    pub created_at: Timestamp,
}

pub struct TicketPolicy;

#[policy]
impl TicketPolicy {
    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub fn view(user: &User, ticket: &Ticket) -> Access {
        if user.is_active && user.id == ticket.requester_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
