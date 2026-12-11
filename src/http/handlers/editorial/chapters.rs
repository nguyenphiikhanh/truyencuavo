use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{AdminAuditLog, Chapter, Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ChapterInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, ascii, alpha_dash, max_length(255))]
    slug: String,
    #[validate(min_value(1))]
    position: i32,
    #[validate(required, max_length(250000))]
    body: String,
    #[serde(default)]
    published: bool,
}

pub async fn edit(chapter: Chapter) -> laravel::Result<Page> {
    let story = Story::find_or_fail(chapter.story_id).await?;
    Ok(inertia::render(
        "Editorial/Chapter",
        props! { story, chapter, body => chapter.body },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    story: Story,
    Valid(input): Valid<ChapterInput>,
) -> laravel::Result<Redirect> {
    let result = laravel::db::transaction(async |_| {
        let chapter = create!(Chapter {
            story_id: story.id,
            title: input.title,
            slug: input.slug,
            position: input.position,
            body: input.body,
            published_at: input.published.then(laravel::now),
        })
        .await?;
        if input.published {
            update!(Story::query().filter(Story::id.eq(story.id)) {
                updated_at: laravel::now(),
            })
            .await?;
        }
        if input.published {
            AdminAuditLog::record(actor.id, "published", "chapter", chapter.id).await?;
        }
        Ok(chapter.id)
    })
    .await;
    redirect_to_chapter(result)
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    chapter: Chapter,
    Valid(input): Valid<ChapterInput>,
) -> laravel::Result<Redirect> {
    let result = laravel::db::transaction(async |_| {
        let mut chapter = Chapter::query()
            .filter(Chapter::id.eq(chapter.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let was_published = chapter.published_at.is_some();
        let published_at = input
            .published
            .then(|| chapter.published_at.unwrap_or_else(|| laravel::now().timestamp()));
        update!(chapter {
            title: input.title,
            slug: input.slug,
            position: input.position,
            body: input.body,
            published_at,
        })
        .await?;
        if input.published || was_published {
            update!(Story::query().filter(Story::id.eq(chapter.story_id)) {
                updated_at: laravel::now(),
            })
            .await?;
        }
        if was_published != input.published {
            let action = if input.published { "published" } else { "unpublished" };
            AdminAuditLog::record(actor.id, action, "chapter", chapter.id).await?;
        }
        Ok(chapter.id)
    })
    .await;
    redirect_to_chapter(result)
}

fn redirect_to_chapter(result: laravel::Result<u64>) -> laravel::Result<Redirect> {
    match result {
        Ok(id) => Ok(Redirect::to(format!("/admin/chuong/{id}"))),
        Err(error) if laravel::db::is_unique_violation(&error) => {
            laravel::validation::invalid!(slug => "Đường dẫn hoặc số thứ tự chương đã được sử dụng trong truyện.");
        }
        Err(error) => Err(error),
    }
}
