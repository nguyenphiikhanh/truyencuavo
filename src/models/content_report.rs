use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::{Chapter, Story};

#[model]
pub struct ContentReport {
    pub id: u64,
    pub user_id: Option<u64>,
    pub story_id: u64,
    pub chapter_id: Option<u64>,
    pub assignee_id: Option<u64>,
    pub description: String,
    #[default]
    pub status: String,
    pub internal_note: Option<String>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub story: BelongsTo<Story>,
    #[belongs_to]
    pub chapter: BelongsTo<Option<Chapter>>,
}
