use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{TicketPolicy, User};

pub async fn show(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(TicketPolicy::create, ()).await?;
    Ok(inertia::render("Guide", props! {}))
}
