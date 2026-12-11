use laravel::auth::Auth;
use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Author, Chapter, Genre, Story, User};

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
        let stories = genre_stories(genre);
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
    if !search.is_empty() || filters.genre.is_some() || filters.completed.is_some() {
        head::merge(Head::new().title("Kết quả tìm truyện").hidden_from_robots());
    } else {
        crate::seo::listing("/truyen", "Danh mục truyện", stories.current_page());
    }
    let genres = Genre::query().order_by(Genre::name).get().await?;
    Ok(inertia::render(
        "Stories/Index",
        props! {
            stories, genres, search, genre => filters.genre, completed => filters.completed, landing => Option::<Genre>::None,
        },
    ))
}

pub async fn genre(Params(slug): Params<String>) -> laravel::Result<Page> {
    let landing = Genre::query().filter(Genre::slug.eq(slug)).first_or_fail().await?;
    let stories = Story::published()
        .with(Story::author)
        .filter(Story::id.is_in(genre_stories(landing.id)))
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .paginate(24)
        .await?;
    let title = format!("Truyện {}", landing.name);
    crate::seo::listing(&format!("/the-loai/{}", landing.slug), &title, stories.current_page());
    match landing.description.as_deref() {
        Some(description) if !description.trim().is_empty() && stories.total() > 0 => {
            head::merge(Head::new().description(crate::seo::excerpt(description, &title)));
        }
        _ => head::merge(Head::new().hidden_from_robots()),
    }
    let genres = Genre::query().order_by(Genre::name).get().await?;
    Ok(inertia::render(
        "Stories/Index",
        props! {
            stories, genres, search => "", genre => landing.id,
            completed => Option::<bool>::None, landing,
        },
    ))
}

fn genre_stories(genre: u64) -> db::Builder {
    db::table("genre_story")
        .filter(col("genre_id").eq(genre))
        .select(["story_id"])
}

pub async fn show(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let story = Story::published()
        .filter(Story::slug.eq(slug))
        .with((Story::author, Story::genres))
        .first_or_fail()
        .await?;
    crate::seo::story(&story.title, &story.slug, &story.description);
    let chapters = db::table("chapters")
        .filter(Chapter::publication_filter(story.id))
        .select(["id", "title", "slug", "position"])
        .order_by("position")
        .get::<ChapterSummary>()
        .await?;

    let shared_genres = db::table("genre_story")
        .filter(col("story_id").eq(story.id))
        .select(["genre_id"]);
    let related_ids = db::table("genre_story")
        .filter(col("genre_id").is_in(shared_genres))
        .select(["story_id"]);
    let related = Story::published()
        .filter(Story::id.ne(story.id) & Story::id.is_in(related_ids))
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc())
        .limit(6)
        .get()
        .await?;
    let ratings = db::table("story_ratings").filter(col("story_id").eq(story.id));
    let rating_count = ratings.count().await?;
    let rating_average = ratings
        .value::<Option<u64>>(db::raw!("CAST(ROUND(AVG(score) * 10) AS UNSIGNED)"))
        .await?
        .flatten();
    let mut my_rating = None;
    let mut followed = false;
    let mut resume_chapter = None;
    if let Some(user) = auth.user().await? {
        my_rating = ratings.filter(col("user_id").eq(user.id)).value::<u8>("score").await?;
        let for_reader = col("user_id").eq(user.id) & col("story_id").eq(story.id);
        followed = db::table("story_follows").filter(for_reader.clone()).exists().await?;
        let chapter_id = db::table("reading_progress")
            .filter(for_reader)
            .value::<Option<u64>>("chapter_id")
            .await?
            .flatten();
        resume_chapter = chapters
            .iter()
            .find(|chapter| Some(chapter.id) == chapter_id)
            .map(|chapter| chapter.slug.as_str());
    }

    Ok(inertia::render(
        "Stories/Show",
        props! { story, chapters, followed, resumeChapter => resume_chapter, ratingCount => rating_count, ratingAverage => rating_average, myRating => my_rating, related },
    ))
}
