use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tickets", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("subject");
            table.text("body");
            table.string("status").default("pending");
            table.string("priority").nullable();
            table.string("category").nullable();
            table.text("summary").nullable();
            table.timestamps();

            table.index(["user_id", "status"]);
        })
        .await
}
