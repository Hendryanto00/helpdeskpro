use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("asset_histories", |table| {
        table.id();
        table.foreign_id("asset_id").constrained().restrict_on_delete();
        table.foreign_id("changed_by").nullable().references("users").null_on_delete();
        table.string("event_type").length(50);
        table.json("old_value").nullable();
        table.json("new_value").nullable();
        table.text("notes").nullable();
        table.timestamp("created_at");
        table.index(["asset_id", "created_at"]);
    }).await
}
