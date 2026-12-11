use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Chapter, ContentReport, Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ReportInput {
    #[validate(required, min_length(5), max_length(2000))]
    description: String,
    #[validate(max_length(255))]
    chapter: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(input): Valid<ReportInput>,
) -> laravel::Result<Redirect> {
    let story = Story::published().filter(Story::slug.eq(slug)).first_or_fail().await?;
    let chapter = match input.chapter {
        Some(slug) => Some(
            Chapter::published(story.id)
                .filter(Chapter::slug.eq(slug))
                .first_or_fail()
                .await?,
        ),
        None => None,
    };
    create!(ContentReport {
        user_id: user.id,
        story_id: story.id,
        chapter_id: chapter.as_ref().map(|chapter| chapter.id),
        description: input.description,
    })
    .await?;

    inertia::flash("reportStatus", "Đã gửi báo lỗi. Cảm ơn bạn!")?;
    let mut destination = format!("/truyen/{}", story.slug);
    if let Some(chapter) = chapter {
        destination.push_str("/chuong/");
        destination.push_str(&chapter.slug);
    }
    Ok(Redirect::to(destination))
}
