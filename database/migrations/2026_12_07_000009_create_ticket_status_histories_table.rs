use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("ticket_status_histories", |table| {
        table.id();
        table.foreign_id("ticket_id").constrained().restrict_on_delete();
        table.foreign_id("changed_by").nullable().references("users").null_on_delete();
        table.string("old_status").length(20).nullable();
        table.string("new_status").length(20);
        table.text("note").nullable();
        table.timestamp("created_at");
        table.index(["ticket_id", "created_at"]);
    }).await
}
