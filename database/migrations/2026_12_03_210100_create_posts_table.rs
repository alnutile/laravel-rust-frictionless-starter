use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("slug").unique();
            table.text("excerpt").nullable();
            table.text("body").nullable();
            table.enumeration("status", ["draft", "published"]).default("draft");
            table.timestamp("published_at").nullable();
            table.boolean("ready_for_ai").default(false);
            table.timestamp("ai_tagged_at").nullable();
            table.timestamps();

            table.index(["status", "published_at"]);
        })
        .await
}
