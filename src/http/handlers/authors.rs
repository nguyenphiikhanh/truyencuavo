use laravel::model::create;
use laravel::prelude::*;

use crate::models::Author;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAuthor {
    #[validate(required, max_length(255), unique(Author::name))]
    name: String,
}

pub async fn store(Valid(input): Valid<NewAuthor>) -> laravel::Result<Redirect> {
    create!(Author { name: input.name }).await?;
    Ok(Redirect::to("/admin"))
}
