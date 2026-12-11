use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Chapter, Story, User};

#[derive(db::FromRow, serde::Serialize)]
struct ReadStory {
    title: String,
    slug: String,
    chapter_slug: Option<String>,
    chapter_title: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let stories = db::table("reading_progress")
        .join("stories", col("stories.id").eq(col("reading_progress.story_id")))
        .left_join(
            "chapters",
            col("chapters.id").eq(col("reading_progress.chapter_id"))
                & col("chapters.story_id").eq(col("stories.id"))
                & col("chapters.published_at").le(laravel::now()),
        )
        .filter(col("reading_progress.user_id").eq(user.id) & Story::published_filter())
        .select((
            "stories.title",
            "stories.slug",
            col("chapters.slug").alias("chapter_slug"),
            col("chapters.title").alias("chapter_title"),
        ))
        .order_by(col("reading_progress.read_at").desc())
        .order_by(col("reading_progress.story_id").desc())
        .paginate::<ReadStory>(24)
        .await?;
    Ok(inertia::render("Library/History", props! { stories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((story_slug, chapter_slug)): Params<(String, String)>,
) -> laravel::Result<Response> {
    let story = Story::published()
        .filter(Story::slug.eq(story_slug))
        .first_or_fail()
        .await?;
    let chapter = Chapter::published(story.id)
        .filter(Chapter::slug.eq(chapter_slug))
        .first_or_fail()
        .await?;
    let read_at = laravel::now();
    let read_on = read_at.in_tz("Asia/Ho_Chi_Minh")?.date();
    db::transaction(async |_| {
        db::table("reading_progress")
            .upsert(
                [values! {
                    user_id: user.id, story_id: story.id, chapter_id: chapter.id, read_at: read_at,
                }],
                ["user_id", "story_id"],
                ["chapter_id", "read_at"],
            )
            .await?;
        db::table("daily_story_reads")
            .upsert(
                [values! { read_on: read_on, story_id: story.id, user_id: user.id }],
                ["read_on", "story_id", "user_id"],
                ["story_id"],
            )
            .await?;
        Ok(())
    })
    .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
