use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("story_features", |table| {
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.primary(["story_id"]);
            table.integer("position");
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.index(["position", "story_id"]);
        })
        .await
}
