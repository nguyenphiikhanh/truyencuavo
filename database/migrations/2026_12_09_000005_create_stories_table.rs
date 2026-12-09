use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stories", |table| {
            table.id();
            table.foreign_id("author_id").constrained();
            table.string("title");
            table.string("slug").unique();
            table.text("description");
            table.boolean("completed").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();
            table.index(["published_at", "updated_at", "id"]);
        })
        .await
}
