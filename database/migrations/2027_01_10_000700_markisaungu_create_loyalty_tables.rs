use laravel::db::Transaction;

/// Create the tier, member, and point entry tables.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("markisaungu_tiers", |table| {
            table.id();
            table.string("name").length(255).unique();
            table.big_integer("threshold_points").default(0);
            table.big_integer("earn_bps").default(100);
            table.json("benefits");
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("markisaungu_members", |table| {
            table.id();
            table.big_integer("contact_id").unique();
            table.string("code").length(64).unique();
            table.big_integer("tier_id").nullable();
            table.big_integer("points_balance").default(0);
            table.timestamp("joined_at");
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["tier_id"]);
        })
        .await?;

    tx.schema()
        .create("markisaungu_point_entries", |table| {
            table.id();
            table
                .foreign_id("member_id")
                .references("markisaungu_members")
                .cascade_on_delete();
            table.big_integer("delta");
            table.string("kind");
            table.string("reason").length(255);
            table.string("reference").nullable();
            table.string("order_key").nullable();
            table.timestamp("expires_at").nullable();
            table.string("idempotency_key").nullable().unique();
            table.timestamp("created_at");

            table.index(["member_id"]);
            table.index(["kind", "expires_at"]);
        })
        .await
}
