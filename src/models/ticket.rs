use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{Asset, TicketCategory, User};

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
    pub asset_id: Option<u64>,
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
    #[belongs_to]
    pub requester: BelongsTo<User>,
    #[belongs_to]
    pub assignee: BelongsTo<Option<User>>,
    #[belongs_to]
    pub asset: BelongsTo<Option<Asset>>,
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

#[model]
pub struct TicketAssignmentHistory {
    pub id: u64,
    pub ticket_id: u64,
    pub assignee_id: u64,
    pub assigned_by_id: u64,
    pub created_at: Timestamp,
    #[belongs_to]
    pub assignee: BelongsTo<User>,
    #[belongs_to]
    pub assigned_by: BelongsTo<User>,
}

pub struct TicketPolicy;

impl Ticket {
    pub async fn status_transitions(&self, user: &User) -> laravel::Result<Vec<TicketStatus>> {
        if !user.is_active {
            return Ok(Vec::new());
        }
        let is_assignee = self.assignee_id == Some(user.id) && user.is_it_support().await?;
        let is_supervisor = user.is_supervisor().await?;
        let can_confirm = user.id == self.requester_id || is_assignee || is_supervisor;
        Ok(match self.status {
            TicketStatus::Assigned | TicketStatus::Reopened if is_assignee || is_supervisor => {
                vec![TicketStatus::InProgress]
            }
            TicketStatus::InProgress if is_assignee => vec![TicketStatus::Pending, TicketStatus::Resolved],
            TicketStatus::Pending if is_assignee => vec![TicketStatus::InProgress],
            TicketStatus::Resolved if can_confirm => vec![TicketStatus::Closed, TicketStatus::Reopened],
            TicketStatus::Closed if can_confirm => vec![TicketStatus::Reopened],
            _ => Vec::new(),
        })
    }
}

#[policy]
impl TicketPolicy {
    pub fn create(user: &User) -> bool {
        user.is_active
    }

    pub async fn view(user: &User, ticket: &Ticket) -> laravel::Result<Access> {
        if user.is_active && user.id == ticket.requester_id {
            return Ok(Access::allow());
        }

        let can_view = user.is_active
            && (user.is_supervisor().await?
                || (user.is_it_support().await?
                    && (ticket.status == TicketStatus::Open || ticket.assignee_id == Some(user.id))));
        Ok(if can_view {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }

    pub async fn work_queue(user: &User) -> laravel::Result<bool> {
        user.can_view_ticket_queue().await
    }

    pub async fn assign(user: &User) -> laravel::Result<bool> {
        Ok(user.is_active && user.is_supervisor().await?)
    }

    pub async fn claim(user: &User) -> laravel::Result<bool> {
        Ok(user.is_active && user.is_it_support().await?)
    }

    pub async fn change_status(user: &User, ticket: &Ticket) -> laravel::Result<bool> {
        Ok(user.is_active
            && (user.is_supervisor().await?
                || (ticket.assignee_id == Some(user.id) && user.is_it_support().await?)
                || (ticket.requester_id == user.id
                    && matches!(ticket.status, TicketStatus::Resolved | TicketStatus::Closed))))
    }

    pub async fn internal_notes(user: &User, ticket: &Ticket) -> laravel::Result<bool> {
        Ok(user.is_active
            && user.id != ticket.requester_id
            && (user.is_supervisor().await?
                || (user.is_it_support().await?
                    && (ticket.status == TicketStatus::Open || ticket.assignee_id == Some(user.id)))))
    }
}
