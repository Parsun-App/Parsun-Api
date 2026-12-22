use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE payments ADD COLUMN IF NOT EXISTS target_order_id UUID REFERENCES orders(id)")
        .statement()
        .await?;
    tx.query("ALTER TABLE payments ALTER COLUMN target_invoice_id DROP NOT NULL")
        .statement()
        .await?;
    tx.schema()
        .create("payment_splits", |table| {
            table.uuid("id");
            table.uuid("payment_id");
            table.uuid("payment_method_id").nullable();
            table.string("source").length(20).default("PAYMENT_METHOD");
            table.decimal("amount", 15, 2);
            table.integer("position").default(0);
            table.string("reference_number").length(100).nullable();
            table.string("voucher_path").length(500).nullable();
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table
                .foreign(["payment_id"])
                .references("payments", ["id"])
                .name("fk_payment_splits_payment")
                .cascade_on_delete();
            table
                .foreign(["payment_method_id"])
                .references("payment_methods", ["id"])
                .name("fk_payment_splits_payment_method")
                .null_on_delete();
            table
                .foreign(["company_id"])
                .references("companies", ["id"])
                .name("fk_payment_splits_company");
            table.index(["payment_id"]).name("idx_payment_splits_payment_id");
            table.index(["payment_method_id"]).name("idx_payment_splits_payment_method_id");
        })
        .await?;
    tx.query("ALTER TABLE payment_splits ADD COLUMN IF NOT EXISTS position INTEGER NOT NULL DEFAULT 0")
        .statement()
        .await?;
    let _ = col("unused");
    Ok(())
}
