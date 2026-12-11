use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Chapter, ChapterComment, Story, User, shorten_quote};

#[laravel::input]
#[validate(authenticated)]
pub struct CommentInput {
    #[validate(required, max_length(2000))]
    body: String,
    #[validate(max_length(250000))]
    quote: Option<String>,
}

pub async fn create(Params((story_slug, chapter_slug)): Params<(String, String)>) -> laravel::Result<Redirect> {
    let story = Story::published()
        .filter(Story::slug.eq(story_slug))
        .first_or_fail()
        .await?;
    let chapter = Chapter::published(story.id)
        .filter(Chapter::slug.eq(chapter_slug))
        .first_or_fail()
        .await?;
    Ok(Redirect::to(format!(
        "/truyen/{}/chuong/{}#binh-luan",
        story.slug, chapter.slug
    )))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((story_slug, chapter_slug)): Params<(String, String)>,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    let story = Story::published()
        .filter(Story::slug.eq(story_slug))
        .first_or_fail()
        .await?;
    let chapter = Chapter::published(story.id)
        .filter(Chapter::slug.eq(chapter_slug))
        .first_or_fail()
        .await?;
    if let Some(quote) = &input.quote
        && !chapter
            .body
            .replace("\r\n", "\n")
            .contains(&quote.replace("\r\n", "\n"))
    {
        laravel::validation::invalid!(quote => "Trích dẫn đã thay đổi. Vui lòng chọn lại hoặc bỏ trích dẫn.");
    }

    create!(ChapterComment {
        chapter_id: chapter.id,
        user_id: user.id,
        body: input.body,
        quote: input.quote.as_deref().map(shorten_quote),
    })
    .await?;

    inertia::flash("commentStatus", "Đã đăng bình luận.")?;
    Ok(Redirect::to(format!(
        "/truyen/{}/chuong/{}#binh-luan",
        story.slug, chapter.slug
    )))
}
