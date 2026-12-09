use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Chapter, Story};

pub async fn show(Params((story_slug, chapter_slug)): Params<(String, String)>) -> laravel::Result<Page> {
    let story = Story::published()
        .filter(Story::slug.eq(story_slug))
        .first_or_fail()
        .await?;
    let chapter = Chapter::published(story.id)
        .filter(Chapter::slug.eq(chapter_slug))
        .first_or_fail()
        .await?;
    let previous = Chapter::published(story.id)
        .filter(Chapter::position.lt(chapter.position))
        .order_by(Chapter::position.desc())
        .value::<_, String>(Chapter::slug)
        .await?;
    let next = Chapter::published(story.id)
        .filter(Chapter::position.gt(chapter.position))
        .order_by(Chapter::position)
        .value::<_, String>(Chapter::slug)
        .await?;

    Ok(inertia::render(
        "Stories/Read",
        props! { story, chapter, body => chapter.body, previous, next },
    ))
}
