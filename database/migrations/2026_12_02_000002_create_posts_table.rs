use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("body");
            table.string("status");
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await
}
