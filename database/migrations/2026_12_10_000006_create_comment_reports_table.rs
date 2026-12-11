use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comment_reports", |table| {
            table.id();
            table.foreign_id("comment_id").references("chapter_comments").cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.text("reason");
            table.timestamp("resolved_at").nullable();
            table.timestamps();
            table.unique(["comment_id", "user_id"]);
            table.index(["resolved_at", "id"]);
        })
        .await
}
