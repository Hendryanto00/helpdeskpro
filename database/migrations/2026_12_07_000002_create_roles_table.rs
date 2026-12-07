use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("roles", |table| {
        table.id();
        table.string("slug").length(50).unique();
        table.string("name").length(100);
    }).await
}
