use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};

use crate::models::{Story, User};

pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let signed_in = auth.user().await?.is_some();
    let latest = Story::published()
        .with(Story::author)
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .limit(8)
        .get()
        .await?;
    Ok(inertia::render("Welcome", props! { signedIn => signed_in, latest }))
}
