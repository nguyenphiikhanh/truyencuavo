use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chapters", |table| {
            table.id();
            table.foreign_id("story_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("slug");
            table.integer("position");
            table.long_text("body");
            table.timestamp("published_at").nullable();
            table.timestamps();
            table.unique(["story_id", "position"]);
            table.unique(["story_id", "slug"]);
        })
        .await
}
