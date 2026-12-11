use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::models::{AUTH_SESSION_VERSION, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, max_length(20))]
    username: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth", props! { registering => false })
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth.attempt(&form.username, &form.password).await?;
    if user.is_locked {
        auth.logout().await?;
        laravel::validation::invalid!(username => "Tài khoản đã bị khóa.");
    }
    session.put(AUTH_SESSION_VERSION, user.session_version);
    Ok(Redirect::intended(crate::http::handlers::account::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
