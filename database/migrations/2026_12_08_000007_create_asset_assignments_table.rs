use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("asset_assignments", |table| {
            table.id();
            table.foreign_id("asset_id").references("assets").restrict_on_delete();
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.foreign_id("assigned_by").references("users").restrict_on_delete();
            table.timestamp("assigned_at");
            table.timestamp("returned_at").nullable();
            table.text("notes").nullable();
            table.index(["asset_id", "returned_at"]);
            table.index(["user_id", "returned_at"]);
        })
        .await
}
