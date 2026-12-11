use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct AdminAuditLog {
    pub id: u64,
    pub actor_id: Option<u64>,
    pub action: String,
    pub resource: String,
    pub resource_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub actor: BelongsTo<Option<User>>,
}

impl AdminAuditLog {
    pub async fn record(actor_id: u64, action: &str, resource: &str, resource_id: u64) -> laravel::Result<()> {
        create!(Self {
            actor_id,
            action,
            resource,
            resource_id
        })
        .await?;
        Ok(())
    }
}
