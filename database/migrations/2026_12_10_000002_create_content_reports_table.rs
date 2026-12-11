use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("content_reports", |table| {
            table.id();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.foreign_id("chapter_id").nullable().constrained().null_on_delete();
            table.foreign_id("assignee_id").nullable().references("users").null_on_delete();
            table.text("description");
            table.string("status").length(24).default("new");
            table.text("internal_note").nullable();
            table.timestamp("resolved_at").nullable();
            table.timestamps();
            table.index(["status", "created_at", "id"]);
        })
        .await
}
