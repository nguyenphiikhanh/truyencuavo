use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chapter_comments", |table| {
            table.id();
            table.foreign_id("chapter_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.text("body");
            table.long_text("quote").nullable();
            table.boolean("is_hidden").default(false);
            table.timestamps();
            table.index(["chapter_id", "is_hidden", "id"]);
        })
        .await
}
