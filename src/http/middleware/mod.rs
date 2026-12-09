mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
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
