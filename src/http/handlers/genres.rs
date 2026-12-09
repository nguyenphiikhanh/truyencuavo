use laravel::model::create;
use laravel::prelude::*;

use crate::models::Genre;

#[laravel::input]
#[validate(authenticated)]
pub struct NewGenre {
    #[validate(required, max_length(255), unique(Genre::name))]
    name: String,
    #[validate(required, ascii, alpha_dash, max_length(255), unique(Genre::slug))]
    slug: String,
}

pub async fn store(Valid(input): Valid<NewGenre>) -> laravel::Result<Redirect> {
    create!(Genre {
        name: input.name,
        slug: input.slug
    })
    .await?;
    Ok(Redirect::to("/admin"))
}
