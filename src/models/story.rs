use laravel::db::Builder;
use laravel::model::{BelongsTo, BelongsToMany, model};
use laravel::time::Timestamp;

use super::{Author, Genre};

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
}

impl Story {
    pub fn published() -> Builder<Self> {
        Self::query().filter(Self::published_at.le(laravel::now()))
    }
}
