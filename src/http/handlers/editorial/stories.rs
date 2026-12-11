use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use super::publication;
use crate::models::{AdminAuditLog, Author, Chapter, Genre, Story, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoryInput {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, ascii, alpha_dash, max_length(255))]
    slug: String,
    #[validate(required, exists(Author::id))]
    author_id: u64,
    #[validate(required, max_length(10000))]
    description: String,
    #[serde(default)]
    completed: bool,
    #[serde(default)]
    published: bool,
    #[validate(date_format("%Y-%m-%dT%H:%M"))]
    publish_at: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(30), each(exists(Genre::id)))]
    genre_ids: Vec<u64>,
}

pub async fn edit(story: Story) -> laravel::Result<Page> {
    let authors = Author::query().order_by(Author::name).get().await?;
    let genres = Genre::query().order_by(Genre::name).get().await?;
    let selected = story.genres().get().await?;
    let chapters = Chapter::query()
        .filter(Chapter::story_id.eq(story.id))
        .order_by(Chapter::position)
        .get()
        .await?;
    Ok(inertia::render(
        "Editorial/Story",
        props! { publicationNow => laravel::now().timestamp(), story, authors, genres, selected, chapters },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<StoryInput>,
) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();
    let published_at = publication::resolve(input.published, input.publish_at.as_deref(), None, now)?;
    let id = laravel::db::transaction(async |_| {
        let story = create!(Story {
            title: &input.title,
            slug: &input.slug,
            author_id: input.author_id,
            description: &input.description,
            completed: input.completed,
            published_at,
        })
        .await?;
        story.genres().sync(&input.genre_ids).await?;
        if let Some(action) = publication::action(None, published_at, now) {
            AdminAuditLog::record(actor.id, action, "story", story.id).await?;
        }
        Ok(story.id)
    })
    .await;
    redirect_to_story(id)
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    story: Story,
    Valid(input): Valid<StoryInput>,
) -> laravel::Result<Redirect> {
    let id = laravel::db::transaction(async |_| {
        let mut story = Story::query()
            .filter(Story::id.eq(story.id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        let now = laravel::now().timestamp();
        let previous = story.published_at;
        let published_at = publication::resolve(input.published, input.publish_at.as_deref(), previous, now)?;
        update!(story {
            title: &input.title,
            slug: &input.slug,
            author_id: input.author_id,
            description: &input.description,
            completed: input.completed,
            published_at,
        })
        .await?;
        story.genres().sync(&input.genre_ids).await?;
        if let Some(action) = publication::action(previous, published_at, now) {
            AdminAuditLog::record(actor.id, action, "story", story.id).await?;
        }
        Ok(story.id)
    })
    .await;
    redirect_to_story(id)
}

fn redirect_to_story(id: laravel::Result<u64>) -> laravel::Result<Redirect> {
    match id {
        Ok(id) => Ok(Redirect::to(format!("/admin/truyen/{id}"))),
        Err(error) if laravel::db::is_unique_violation(&error) => {
            laravel::validation::invalid!(slug => "Đường dẫn truyện đã được sử dụng.");
        }
        Err(error) => Err(error),
    }
}
