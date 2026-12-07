mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn ensure_active_user(
    auth: laravel::auth::Auth<crate::models::User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| !user.is_active) {
        auth.logout().await?;
        return Ok(Redirect::to("/login").into_response());
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
