use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("daily_story_reads", |table| {
            table.date("read_on");
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.primary(["read_on", "story_id", "user_id"]);
        })
        .await
}
