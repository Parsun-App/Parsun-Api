use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("credit_notes", |table| {
            table.uuid("id");
            table.string("note_number").length(20);
            table.uuid("customer_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.string("reason").length(500);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["note_number"]).name("credit_notes_note_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_credit_notes_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_credit_notes_created_by");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_credit_notes_customer");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_credit_notes_invoice");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["note_number"]).name("idx_credit_notes_note_number");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["customer_id"]).name("idx_credit_notes_customer_id");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["invoice_id"]).name("idx_credit_notes_invoice_id");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["created_at"]).name("idx_credit_notes_created_at");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["created_by"]).name("fk_credit_notes_created_by");
        })
        .await?;
    tx.schema()
        .alter("credit_notes", |table| {
            table.index(["company_id"]).name("fk_credit_notes_company");
        })
        .await?;
    tx.schema()
        .create("credit_note_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_credit_note_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("credit_note_number_sequence", |table| {
            table.index(["company_id"]).name("fk_credit_note_number_sequence_company");
        })
        .await?;
    Ok(())
}
