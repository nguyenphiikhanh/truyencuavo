use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::model::Relation;

use crate::models::{Chapter, Genre, Story};

#[derive(db::FromRow, serde::Serialize)]
struct FeaturedStory {
    id: u64,
    title: String,
    slug: String,
    completed: bool,
}

#[derive(serde::Serialize)]
struct CatalogStory {
    id: u64,
    title: String,
    slug: String,
    author_name: String,
    completed: bool,
    chapter_count: u64,
}

pub async fn show() -> laravel::Result<Page> {
    let recent = Story::published()
        .with(Story::author)
        .order_by(Story::updated_at.desc())
        .order_by(Story::id.desc());

    let latest = recent
        .clone()
        .with_count(Story::chapters.query(|chapters| chapters.filter(Chapter::published_at.le(laravel::now()))))
        .paginate(18)
        .await?
        .map(|story| CatalogStory {
            id: story.id,
            title: story.title,
            slug: story.slug,
            author_name: story.author.name.clone(),
            completed: story.completed,
            chapter_count: story.chapters.count(),
        });
    crate::seo::listing("/", "Truyện chữ tiếng Việt", latest.current_page());
    let serials = recent
        .clone()
        .filter(Story::completed.eq(false))
        .limit(12)
        .get()
        .await?;
    let completed = recent.filter(Story::completed.eq(true)).limit(12).get().await?;
    let genres = Genre::query().order_by(Genre::name).limit(10).get().await?;

    let now = laravel::now();
    let featured = db::table("story_features")
        .join("stories", col("stories.id").eq(col("story_features.story_id")))
        .filter(
            Story::published_filter()
                & (col("story_features.starts_at").is_null() | col("story_features.starts_at").le(now.clone()))
                & (col("story_features.ends_at").is_null() | col("story_features.ends_at").gt(now)),
        )
        .select(["stories.id", "stories.title", "stories.slug", "stories.completed"])
        .order_by(col("story_features.position").asc())
        .order_by(col("story_features.story_id").asc())
        .limit(12)
        .get::<FeaturedStory>()
        .await?;

    Ok(inertia::render(
        "Welcome",
        props! { latest, serials, completed, genres, featured },
    ))
}
