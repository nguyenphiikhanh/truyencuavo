use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("story_ratings", |table| {
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.tiny_integer("score").unsigned();
            table.primary(["story_id", "user_id"]);
        })
        .await
}
