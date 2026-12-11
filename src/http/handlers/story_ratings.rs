use laravel::db::{self, values};
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Rating {
    #[validate(min_value(1), max_value(5))]
    score: u8,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(input): Valid<Rating>,
) -> laravel::Result<Redirect> {
    let story = Story::published().filter(Story::slug.eq(slug)).first_or_fail().await?;
    db::table("story_ratings")
        .upsert(
            [values! { story_id: story.id, user_id: user.id, score: input.score }],
            ["story_id", "user_id"],
            ["score"],
        )
        .await?;
    inertia::flash("ratingStatus", "Đã lưu đánh giá.")?;
    Ok(Redirect::to(format!("/truyen/{}", story.slug)))
}
