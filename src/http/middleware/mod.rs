mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn ensure_current_session(
    auth: Auth<crate::models::User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await? {
        let version = request
            .session()?
            .get::<u64>(crate::models::AUTH_SESSION_VERSION)
            .unwrap_or_default();
        if user.is_locked || version != user.session_version {
            auth.logout().await?;
        }
    }
    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_admin(request: Request, next: Next) -> laravel::Result<Response> {
    use crate::models::{User, UserPolicy};

    let Some(user) = request.user::<User>().await? else {
        return Err(laravel::abort(401));
    };
    user.authorize(UserPolicy::access_admin, &user).await?;
    Ok(next.run(request).await)
}
