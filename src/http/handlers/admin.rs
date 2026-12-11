use laravel::inertia::{self, Page, props};

use crate::models::{Author, ContentReport, Genre, Story};

pub async fn show() -> laravel::Result<Page> {
    let stories = Story::query()
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .paginate(24)
        .await?;
    let authors = Author::query().order_by(Author::name).get().await?;
    let genres = Genre::query().order_by(Genre::name).get().await?;

    let open_reports = ContentReport::query()
        .filter(ContentReport::status.ne("resolved"))
        .count()
        .await?;

    Ok(inertia::render(
        "Admin",
        props! { publicationNow => laravel::now().timestamp(), stories, authors, genres, openReports => open_reports },
    ))
}
