use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{
    CommentVisibility, Ticket, TicketAssignmentHistory, TicketCategory, TicketComment, TicketPolicy, TicketPriority,
    TicketStatus, TicketStatusHistory, User,
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    Newest,
    Oldest,
}

#[laravel::query]
pub struct Filters {
    #[validate(max_length(200))]
    search: Option<String>,
    status: Option<TicketStatus>,
    priority: Option<TicketPriority>,
    category_id: Option<u64>,
    sort: Option<Sort>,
}

#[derive(Serialize)]
struct CategoryOption {
    id: u64,
    name: String,
    is_active: bool,
}

#[derive(Serialize)]
struct CommentData {
    id: u64,
    body: String,
    visibility: CommentVisibility,
    author_name: String,
    created_at: laravel::time::Timestamp,
}

#[laravel::input(fills = Ticket)]
#[validate(authorize(TicketPolicy::create))]
pub struct StoreTicket {
    #[validate(required, max_length(200))]
    subject: String,
    #[validate(required, max_length(10000))]
    description: String,
    #[validate(required, exists(TicketCategory::id, filter = TicketCategory::is_active.eq(true)))]
    category_id: u64,
    priority: TicketPriority,
}

pub async fn index(actor: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::create, ()).await?;
    let mut query = Ticket::query()
        .filter(Ticket::requester_id.eq(actor.id))
        .with(Ticket::category);
    if let Some(search) = &filters.search {
        query = query.filter(Ticket::ticket_number.contains(search) | Ticket::subject.contains(search));
    }
    if let Some(status) = filters.status {
        query = query.filter(Ticket::status.eq(status));
    }
    if let Some(priority) = filters.priority {
        query = query.filter(Ticket::priority.eq(priority));
    }
    if let Some(category_id) = filters.category_id {
        query = query.filter(Ticket::category_id.eq(category_id));
    }
    let sort = if matches!(filters.sort, Some(Sort::Oldest)) {
        "oldest"
    } else {
        "newest"
    };
    query = if sort == "oldest" {
        query.order_by(Ticket::created_at).order_by(Ticket::id)
    } else {
        query.order_by(Ticket::created_at.desc()).order_by(Ticket::id.desc())
    };
    let tickets = query.paginate(15).await?.with_query_string();
    let categories = category_options(false).await?;

    Ok(inertia::render(
        "tickets/Index",
        props! {
            tickets, categories, priorities => TicketPriority::ALL, statuses => TicketStatus::ALL,
            filters => props! { search => filters.search.unwrap_or_default(), status => filters.status,
                priority => filters.priority, category_id => filters.category_id, sort }
        },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::create, ()).await?;
    let categories = category_options(true).await?;
    Ok(inertia::render(
        "tickets/Create",
        props! { categories, priorities => TicketPriority::ALL },
    ))
}

pub async fn store(actor: Authenticated<User>, Valid(input): Valid<StoreTicket>) -> laravel::Result<Redirect> {
    let ticket = db::transaction(async |_| {
        let category = TicketCategory::query()
            .filter(TicketCategory::id.eq(input.category_id))
            .shared_lock()
            .first()
            .await?;
        if !category.is_some_and(|category| category.is_active) {
            invalid!(category_id => "Kategori tidak aktif atau tidak tersedia. Pilih kategori lain.");
        }
        let ticket = create!(Ticket {
            ticket_number: format!("HD-{}", laravel::str::ulid()),
            requester_id: actor.id,
            status: TicketStatus::Open,
            ..input
        })
        .await?;
        create!(TicketStatusHistory {
            ticket_id: ticket.id,
            changed_by: actor.id,
            new_status: TicketStatus::Open,
            note: "Tiket dibuat.",
            created_at: laravel::now(),
        })
        .await?;
        let subject_id = ticket.id;
        let actor_id = actor.id;
        let now = laravel::now().timestamp();
        let properties = serde_json::json!({ "ticket_number": ticket.ticket_number, "category_id": ticket.category_id,
            "priority": ticket.priority, "status": ticket.status });
        db::query!(
            "INSERT INTO activity_logs (user_id, action, subject_type, subject_id, properties, created_at)
            VALUES ({actor_id}, 'ticket.created', 'ticket', {subject_id}, {properties}, {now})"
        )
        .insert()
        .await?;
        Ok(ticket)
    })
    .await?;

    Ok(redirect!(show, &ticket).with("status", "Tiket berhasil dibuat."))
}

pub async fn show(actor: Authenticated<User>, ticket: Ticket) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::view, &ticket).await?;
    let ticket = Ticket::query()
        .filter(Ticket::id.eq(ticket.id))
        .with((Ticket::category, Ticket::requester, Ticket::assignee))
        .first()
        .await?
        .or_abort(404)?;
    let category = TicketCategory::find_or_fail(ticket.category_id).await?;
    let requester = User::find_or_fail(ticket.requester_id).await?;
    let assignee = if let Some(assignee_id) = ticket.assignee_id {
        Some(User::find_or_fail(assignee_id).await?)
    } else {
        None
    };
    let histories = TicketStatusHistory::query()
        .filter(TicketStatusHistory::ticket_id.eq(ticket.id))
        .order_by(TicketStatusHistory::id)
        .get()
        .await?;
    let assignment_histories = TicketAssignmentHistory::query()
        .filter(TicketAssignmentHistory::ticket_id.eq(ticket.id))
        .with((TicketAssignmentHistory::assignee, TicketAssignmentHistory::assigned_by))
        .order_by(TicketAssignmentHistory::id)
        .get()
        .await?;
    let transitions = ticket.status_transitions(&actor).await?;
    let can_use_internal_notes = actor.can(TicketPolicy::internal_notes, &ticket).await?;
    let mut comments = TicketComment::query().filter(TicketComment::ticket_id.eq(ticket.id));
    if !can_use_internal_notes {
        comments = comments.filter(TicketComment::visibility.eq(CommentVisibility::Public));
    }
    let comments = comments
        .with(TicketComment::user)
        .order_by(TicketComment::id.desc())
        .paginate(20)
        .await?
        .map(|comment| CommentData {
            id: comment.id,
            author_name: comment.user.name.clone(),
            body: comment.body,
            visibility: comment.visibility,
            created_at: comment.created_at,
        })
        .with_query_string();
    let back_url = if actor.can_view_ticket_queue().await? {
        "/tickets/queue"
    } else {
        "/tickets"
    };
    let back_label = if actor.can_view_ticket_queue().await? {
        "Kembali ke Antrean"
    } else {
        "Kembali ke Tiket Saya"
    };
    Ok(inertia::render(
        "tickets/Show",
        props! {
            ticket, category, histories, assignment_histories, transitions, comments, can_use_internal_notes,
            requester_name => requester.name,
            assignee_name => assignee.map(|user| user.name),
            back_url, back_label
        },
    ))
}

async fn category_options(active_only: bool) -> laravel::Result<Vec<CategoryOption>> {
    let mut query = TicketCategory::query();
    if active_only {
        query = query.filter(TicketCategory::is_active.eq(true));
    }
    Ok(query
        .order_by(TicketCategory::name)
        .order_by(TicketCategory::id)
        .get()
        .await?
        .into_iter()
        .map(|category| CategoryOption {
            id: category.id,
            name: category.name,
            is_active: category.is_active,
        })
        .collect())
}
