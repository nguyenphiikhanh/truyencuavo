use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Chapter, ChapterComment, Story};

pub async fn show(Params((story_slug, chapter_slug)): Params<(String, String)>) -> laravel::Result<Page> {
    let story = Story::published()
        .filter(Story::slug.eq(story_slug))
        .first_or_fail()
        .await?;
    let chapter = Chapter::published(story.id)
        .filter(Chapter::slug.eq(chapter_slug))
        .first_or_fail()
        .await?;
    crate::seo::chapter(
        &story.title,
        &story.slug,
        &chapter.title,
        &chapter.slug,
        chapter.position,
        &chapter.body,
    );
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

    let comments = ChapterComment::query()
        .filter(ChapterComment::chapter_id.eq(chapter.id) & ChapterComment::is_hidden.eq(false))
        .with(ChapterComment::user)
        .order_by(ChapterComment::id.desc())
        .paginate(15)
        .await?
        .map(|comment| {
            serde_json::json!({
                "id": comment.id,
                "body": comment.body,
                "quote": comment.quote,
                "author": comment.user.as_ref().map(|user| &user.name),
            })
        });

    Ok(inertia::render(
        "Stories/Read",
        props! { story, chapter, body => chapter.body, previous, next, comments },
    ))
}
