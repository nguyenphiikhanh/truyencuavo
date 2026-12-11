use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct CommentReport {
    pub id: u64,
    pub comment_id: u64,
    pub user_id: Option<u64>,
    pub reason: String,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
