mod samples;

use laravel::db::seeder;
use laravel::model::{FoundOrCreated, create};

use crate::models::{Author, Chapter, Genre, Story};

use samples::STORIES;

pub(super) struct SampleStory {
    title: &'static str,
    slug: &'static str,
    author: &'static str,
    description: &'static str,
    genres: &'static [(&'static str, &'static str)],
    published: bool,
    completed: bool,
    chapters: &'static [SampleChapter],
}

pub(super) struct SampleChapter {
    title: &'static str,
    body: &'static str,
    published: bool,
}

/// Seed sample stories, authors, genres, and chapters.
#[seeder]
pub async fn story_catalog() -> laravel::Result<()> {
    let now = laravel::now().timestamp();

    for sample in STORIES {
        let author = Author::first_or_create(Author::name.eq(sample.author), create!(Author { .. })).await?;

        let story = Story::first_or_create(
            Story::slug.eq(sample.slug),
            create!(Story {
                author_id: author.id,
                title: sample.title,
                description: sample.description,
                completed: sample.completed,
                published_at: sample.published.then_some(now),
                ..
            }),
        )
        .found_or_created()
        .await?;

        let FoundOrCreated::Created(story) = story else {
            continue;
        };

        let mut genre_ids = Vec::with_capacity(sample.genres.len());
        for &(name, slug) in sample.genres {
            let genre = Genre::first_or_create(Genre::slug.eq(slug), create!(Genre { name, .. })).await?;
            genre_ids.push(genre.id);
        }
        story.genres().attach(genre_ids).await?;

        for (index, chapter) in sample.chapters.iter().enumerate() {
            let position = index as i32 + 1;
            create!(Chapter {
                story_id: story.id,
                title: chapter.title,
                slug: format!("chuong-{position}"),
                position,
                body: chapter.body,
                published_at: chapter.published.then_some(now),
            })
            .await?;
        }
    }

    Ok(())
}
