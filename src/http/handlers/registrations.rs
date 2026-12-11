use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{AUTH_SESSION_VERSION, User};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, min_length(6), max_length(20), unique(User::username))]
    username: String,
    #[validate(required, min_length(8), max_length(16))]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth", props! { registering => true })
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let result = create!(User {
        name: &form.username,
        username: &form.username,
        password: &form.password,
    })
    .await;

    let user = match result {
        Err(error) if laravel::db::is_unique_violation(&error) => {
            invalid!(username => "Tên đăng nhập đã được sử dụng.");
        }
        result => result?,
    };

    auth.login(&user).await?;
    session.put(AUTH_SESSION_VERSION, user.session_version);
    Ok(Redirect::to("/tai-khoan"))
}
