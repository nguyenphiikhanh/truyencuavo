use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Author, Chapter, Genre, Story};

#[derive(db::FromRow, serde::Serialize)]
struct ChapterSummary {
    id: u64,
    title: String,
    slug: String,
    position: i32,
}

#[laravel::query]
pub struct StoryFilters {
    q: Option<String>,
    genre: Option<u64>,
    completed: Option<bool>,
}

pub async fn index(Query(filters): Query<StoryFilters>) -> laravel::Result<Page> {
    let mut query = Story::published().with(Story::author);
    let search = filters
        .q
        .unwrap_or_default()
        .trim()
        .chars()
        .take(100)
        .collect::<String>();
    if !search.is_empty() {
        let authors = Author::query()
            .filter(Author::name.contains(&search))
            .select_column(Author::id);
        query = query.filter(Story::title.contains(&search) | Story::author_id.is_in(authors));
    }
    if let Some(genre) = filters.genre {
        let stories = db::table("genre_story")
            .filter(db::col("genre_id").eq(genre))
            .select(["story_id"]);
        query = query.filter(Story::id.is_in(stories));
    }
    if let Some(completed) = filters.completed {
        query = query.filter(Story::completed.eq(completed));
    }

    let stories = query
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .paginate(24)
        .await?
        .with_query_string();
    let genres = Genre::query().order_by(Genre::name).get().await?;
    Ok(inertia::render(
        "Stories/Index",
        props! {
            stories, genres, search, genre => filters.genre, completed => filters.completed,
        },
    ))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let story = Story::published()
        .filter(Story::slug.eq(slug))
        .with((Story::author, Story::genres))
        .first_or_fail()
        .await?;
    let chapters = db::table("chapters")
        .filter(Chapter::publication_filter(story.id))
        .select(["id", "title", "slug", "position"])
        .order_by("position")
        .get::<ChapterSummary>()
        .await?;

    Ok(inertia::render("Stories/Show", props! { story, chapters }))
}
