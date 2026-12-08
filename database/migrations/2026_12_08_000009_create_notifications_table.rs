use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("notifications", |table| {
        table.id();
        table.foreign_id("user_id").constrained().cascade_on_delete();
        table.foreign_id("ticket_id").constrained().cascade_on_delete();
        table.string("kind").length(50);
        table.string("title").length(200);
        table.string("body").length(500);
        table.boolean("is_internal").default(false);
        table.timestamp("read_at").nullable();
        table.timestamp("created_at");
        table.index(["user_id", "read_at", "created_at"]);
    }).await
}
