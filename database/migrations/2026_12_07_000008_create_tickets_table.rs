use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("tickets", |table| {
        table.id();
        table.string("ticket_number").length(30).unique();
        table.foreign_id("requester_id").references("users").restrict_on_delete();
        table.foreign_id("assignee_id").nullable().references("users").restrict_on_delete();
        table.foreign_id("category_id").references("ticket_categories").restrict_on_delete();
        table.string("subject").length(200);
        table.text("description");
        table.string("priority").length(20).default("medium");
        table.string("status").length(20).default("open");
        table.timestamp("resolved_at").nullable();
        table.timestamp("closed_at").nullable();
        table.timestamps();
        table.index(["requester_id", "created_at"]);
        table.index(["requester_id", "status"]);
        table.index(["status", "priority", "created_at"]);
        table.index(["assignee_id", "status"]);
    }).await
}
