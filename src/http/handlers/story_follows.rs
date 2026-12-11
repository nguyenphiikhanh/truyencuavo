use laravel::db::{self, col, values};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Story, User};

#[derive(db::FromRow, serde::Serialize)]
struct FollowedStory {
    title: String,
    slug: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let stories = db::table("story_follows")
        .join("stories", col("stories.id").eq(col("story_follows.story_id")))
        .filter(col("story_follows.user_id").eq(user.id) & Story::published_filter())
        .select(["stories.title", "stories.slug"])
        .order_by(col("followed_at").desc())
        .order_by(col("story_follows.story_id").desc())
        .paginate::<FollowedStory>(24)
        .await?;
    Ok(inertia::render("Library/Follows", props! { stories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
) -> laravel::Result<Redirect> {
    let story = Story::published().filter(Story::slug.eq(slug)).first_or_fail().await?;
    db::table("story_follows")
        .upsert(
            [values! { user_id: user.id, story_id: story.id, followed_at: laravel::now() }],
            ["user_id", "story_id"],
            ["story_id"],
        )
        .await?;
    Ok(Redirect::to(format!("/truyen/{}", story.slug)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
) -> laravel::Result<Redirect> {
    let story = Story::published().filter(Story::slug.eq(slug)).first_or_fail().await?;
    db::table("story_follows")
        .filter(col("user_id").eq(user.id) & col("story_id").eq(story.id))
        .delete()
        .await?;
    Ok(Redirect::to(format!("/truyen/{}", story.slug)))
}
