use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_targets", |table| {
            table.uuid("id");
            table.uuid("payment_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table
                .foreign(["payment_id"])
                .references("payments", ["id"])
                .name("fk_payment_targets_payment")
                .cascade_on_delete();
            table
                .foreign(["invoice_id"])
                .references("invoices", ["id"])
                .name("fk_payment_targets_invoice");
            table
                .foreign(["company_id"])
                .references("companies", ["id"])
                .name("fk_payment_targets_company");
            table
                .unique(["payment_id", "invoice_id"])
                .name("payment_targets_payment_invoice_unique");
            table.index(["payment_id"]).name("idx_payment_targets_payment_id");
            table.index(["invoice_id"]).name("idx_payment_targets_invoice_id");
        })
        .await?;
    let _ = col("unused");
    Ok(())
}
