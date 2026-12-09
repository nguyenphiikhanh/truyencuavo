use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("genres", |table| {
            table.id();
            table.string("name").unique();
            table.string("slug").unique();
            table.timestamps();
        })
        .await
}
