use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_attachments", |table| {
            table.id();
            table.foreign_id("ticket_id").constrained().restrict_on_delete();
            table.foreign_id("comment_id").nullable().references("ticket_comments").restrict_on_delete();
            table.foreign_id("uploaded_by").references("users").restrict_on_delete();
            table.string("original_name");
            table.string("storage_path");
            table.string("mime_type").length(100);
            table.big_integer("size_bytes").unsigned();
            table.timestamps();
            table.index(["ticket_id", "comment_id"]);
        })
        .await
}
