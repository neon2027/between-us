use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("call_usages", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("month");
            table.string("kind");
            table.integer("minutes").default(0);
            table.timestamp("last_counted_at").nullable();
            table.timestamps();

            table.unique(["user_id", "month", "kind"]);
        })
        .await
}
