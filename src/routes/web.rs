use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    activity_logs, asset_archives, asset_assignments, asset_categories, asset_returns, assets, assigned_tickets,
    dashboard, guides, locations, notifications, sessions, ticket_assignments, ticket_attachments, ticket_categories,
    ticket_claims, ticket_comments, ticket_queue, ticket_statuses, tickets, users, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/guide", guides::show);
        route.post("/logout", sessions::destroy);
        route.get("/notifications", notifications::index);
        route.put("/notifications/{notification}", notifications::update);
        route.get("/activity-logs", activity_logs::index);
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
        route.get("/asset-categories", asset_categories::index);
        route.get("/asset-categories/create", asset_categories::create);
        route.post("/asset-categories", asset_categories::store);
        route.get("/asset-categories/{asset_category}/edit", asset_categories::edit);
        route.put("/asset-categories/{asset_category}", asset_categories::update);
        route.get("/locations", locations::index);
        route.get("/locations/create", locations::create);
        route.post("/locations", locations::store);
        route.get("/locations/{location}/edit", locations::edit);
        route.put("/locations/{location}", locations::update);
        route.get("/assets", assets::index);
        route.get("/assets/create", assets::create);
        route.post("/assets", assets::store);
        route.get("/assets/{asset}/edit", assets::edit);
        route.put("/assets/{asset}", assets::update);
        route.get("/assets/{asset}", assets::show);
        route.post("/assets/{asset}/assignments", asset_assignments::store);
        route.post("/assets/{asset}/returns", asset_returns::store);
        route.post("/assets/{asset}/archive", asset_archives::store);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
