use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{User, UserPolicy};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::access_admin, &user).await?;

    Ok(inertia::render("Admin", props! {}))
}
