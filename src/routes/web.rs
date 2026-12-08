use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    assigned_tickets, dashboard, sessions, ticket_assignments, ticket_attachments, ticket_categories, ticket_claims,
    ticket_comments, ticket_queue, ticket_statuses, tickets, users,
};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);
        route.get("/tickets", tickets::index);
        route.get("/tickets/create", tickets::create);
        route.post("/tickets", tickets::store);
        route.get("/tickets/queue", ticket_queue::index);
        route.get("/tickets/assigned", assigned_tickets::index);
        route.post("/tickets/{ticket}/assignments", ticket_assignments::store);
        route.post("/tickets/{ticket}/claim", ticket_claims::store);
        route.post("/tickets/{ticket}/statuses", ticket_statuses::store);
        route.post("/tickets/{ticket}/comments", ticket_comments::store);
        route.get("/tickets/{ticket}", tickets::show);
        route.get("/ticket-attachments/{ticket_attachment}", ticket_attachments::show);
        route.get("/users", users::index);
        route.get("/users/create", users::create);
        route.post("/users", users::store);
        route.get("/users/{user}/edit", users::edit);
        route.put("/users/{user}", users::update);
        route.get("/ticket-categories", ticket_categories::index);
        route.get("/ticket-categories/create", ticket_categories::create);
        route.post("/ticket-categories", ticket_categories::store);
        route.get("/ticket-categories/{ticket_category}/edit", ticket_categories::edit);
        route.put("/ticket-categories/{ticket_category}", ticket_categories::update);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
