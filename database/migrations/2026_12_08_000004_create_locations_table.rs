use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("locations", |table| {
            table.id();
            table.string("name").length(100);
            table.foreign_id("parent_id").nullable().references("locations").restrict_on_delete();
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index(["parent_id", "is_active"]);
        })
        .await
}
