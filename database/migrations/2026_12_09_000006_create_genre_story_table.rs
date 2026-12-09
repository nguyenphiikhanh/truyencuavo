use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("genre_story", |table| {
            table.foreign_id("genre_id").constrained().cascade_on_delete();
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.unique(["genre_id", "story_id"]);
        })
        .await
}
