use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tickets", |table| {
            table.foreign_id("asset_id").nullable().references("assets").restrict_on_delete();
            table.index("asset_id");
        })
        .await
}
