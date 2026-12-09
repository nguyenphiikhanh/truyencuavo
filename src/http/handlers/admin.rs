use laravel::inertia::{self, Page, props};

use crate::models::{Author, Genre, Story};

pub async fn show() -> laravel::Result<Page> {
    let stories = Story::query()
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .paginate(24)
        .await?;
    let authors = Author::query().order_by(Author::name).get().await?;
    let genres = Genre::query().order_by(Genre::name).get().await?;

    Ok(inertia::render("Admin", props! { stories, authors, genres }))
}
