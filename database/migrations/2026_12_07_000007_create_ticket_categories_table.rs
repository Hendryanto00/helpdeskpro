use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_categories", |table| {
            table.id();
            table.string("name").length(100).unique();
            table.text("description").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
