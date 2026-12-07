use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{dashboard, sessions, ticket_categories, tickets, users};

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
        route.get("/tickets/{ticket}", tickets::show);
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
