use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_comments", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().restrict_on_delete();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.text("body");
            table.string("visibility").length(20);
            table.timestamps();
            table.index(["ticket_id", "visibility", "id"]);
        })
        .await
}
