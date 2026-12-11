use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reading_progress", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.foreign_id("chapter_id").nullable().constrained().null_on_delete();
            table.timestamp("read_at");
            table.primary(["user_id", "story_id"]);
            table.index(["user_id", "read_at", "story_id"]);
        })
        .await
}
