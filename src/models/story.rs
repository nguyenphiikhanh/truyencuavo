use laravel::db::{Builder, Condition};
use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::time::Timestamp;

use super::{Author, Chapter, Genre};

#[model]
pub struct Story {
    pub id: u64,
    pub author_id: u64,
    pub title: String,
    pub slug: String,
    pub description: String,
    #[default]
    pub completed: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub author: BelongsTo<Author>,
    #[belongs_to_many]
    pub genres: BelongsToMany<Genre>,
    #[has_many]
    pub chapters: HasMany<Chapter>,
}

impl Story {
    pub fn published() -> Builder<Self> {
        Self::query().filter(Self::published_filter())
    }

    pub fn published_filter() -> Condition {
        Self::published_at.le(laravel::now())
    }
}
