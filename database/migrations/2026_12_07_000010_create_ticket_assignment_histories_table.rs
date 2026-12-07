use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_assignment_histories", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().restrict_on_delete();
            table.foreign_id("assignee_id").references("users").restrict_on_delete();
            table.foreign_id("assigned_by_id").references("users").restrict_on_delete();
            table.timestamp("created_at");
            table.index(["ticket_id", "created_at"]);
        })
        .await
}
