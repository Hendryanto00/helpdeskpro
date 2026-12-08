use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("assets", |table| {
        table.id();
        table.string("asset_code").length(50).unique();
        table.foreign_id("asset_category_id").constrained().restrict_on_delete();
        table.string("name").length(150);
        table.string("brand").length(100).nullable();
        table.string("model").length(100).nullable();
        table.string("serial_number").length(150).nullable();
        table.date("purchase_date").nullable();
        table.date("warranty_until").nullable();
        table.string("condition").length(20).default("good");
        table.string("status").length(20).default("available");
        table.foreign_id("location_id").nullable().constrained().restrict_on_delete();
        table.text("notes").nullable();
        table.timestamps();
        table.index(["asset_category_id", "status"]);
        table.index(["serial_number"]);
    }).await
}
