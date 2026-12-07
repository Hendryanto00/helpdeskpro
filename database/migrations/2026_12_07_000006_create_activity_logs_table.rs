use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema().create("activity_logs", |table| {
        table.id();
        table.foreign_id("user_id").nullable().constrained().null_on_delete();
        table.string("action").length(100);
        table.string("subject_type").length(100);
        table.big_integer("subject_id").unsigned();
        table.json("properties");
        table.timestamp("created_at");
        table.index(["subject_type", "subject_id"]);
    }).await
}
