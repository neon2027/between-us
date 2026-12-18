use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("calls", |table| {
            table.id();
            table.string("code").unique();
            table.string("kind");
            table.foreign_id("host_id").references("users").cascade_on_delete();
            table.timestamps();
        })
        .await
}
