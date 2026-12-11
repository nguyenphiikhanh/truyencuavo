use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("genres", |table| {
            table.text("description").nullable();
        })
        .await
}
