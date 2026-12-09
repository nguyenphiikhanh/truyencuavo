use laravel::db::{Builder, Condition};
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Chapter {
    pub id: u64,
    pub story_id: u64,
    pub title: String,
    pub slug: String,
    pub position: i32,
    #[serde(skip)]
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Chapter {
    pub fn published(story_id: u64) -> Builder<Self> {
        Self::query().filter(Self::publication_filter(story_id))
    }

    pub fn publication_filter(story_id: u64) -> Condition {
        Self::story_id.eq(story_id) & Self::published_at.le(laravel::now())
    }
}
