use laravel::inertia::{self, Page, props};

use crate::models::AdminAuditLog;

pub async fn index() -> laravel::Result<Page> {
    let entries = AdminAuditLog::query()
        .with(AdminAuditLog::actor)
        .order_by(AdminAuditLog::created_at.desc())
        .order_by(AdminAuditLog::id.desc())
        .paginate(24)
        .await?;
    Ok(inertia::render("Editorial/AuditLogs", props! { entries }))
}
