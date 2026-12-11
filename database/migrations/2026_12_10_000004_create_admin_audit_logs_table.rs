use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_audit_logs", |table| {
            table.id();
            table.foreign_id("actor_id").nullable().references("users").null_on_delete();
            table.string("action").length(40);
            table.string("resource").length(24);
            table.big_integer("resource_id").unsigned();
            table.timestamps();
            table.index(["created_at", "id"]);
        })
        .await
}
