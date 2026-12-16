use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("-- Returns: returns, return lines, allocations and cancelled return allocations.
CREATE TABLE returns (
id uuid NOT NULL,
return_number varchar(20) NOT NULL,
invoice_id uuid NOT NULL,
customer_id uuid NOT NULL,
return_type varchar(20) NOT NULL,
reason varchar(500) NOT NULL,
total decimal(15,2) NOT NULL DEFAULT '0.00',
created_by uuid NOT NULL,
created_by_name varchar(200) NOT NULL,
created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
company_id uuid NOT NULL DEFAULT '92000000-0000-0000-0000-000000000001',
PRIMARY KEY (id),
CONSTRAINT returns_return_number UNIQUE (return_number),
CONSTRAINT fk_returns_company FOREIGN KEY (company_id) REFERENCES companies (id),
CONSTRAINT fk_returns_created_by FOREIGN KEY (created_by) REFERENCES users (id),
CONSTRAINT fk_returns_customer FOREIGN KEY (customer_id) REFERENCES customers (id),
CONSTRAINT fk_returns_invoice FOREIGN KEY (invoice_id) REFERENCES invoices (id)
)").statement().await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["return_number"]).name("idx_returns_return_number");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["invoice_id"]).name("idx_returns_invoice_id");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["customer_id"]).name("idx_returns_customer_id");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["return_type"]).name("idx_returns_return_type");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["created_at"]).name("idx_returns_created_at");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["created_by"]).name("fk_returns_created_by");
        })
        .await?;
    tx.schema()
        .alter("returns", |table| {
            table.index(["company_id"]).name("fk_returns_company");
        })
        .await?;
    tx.schema()
        .create("return_lines", |table| {
            table.uuid("id");
            table.uuid("return_id");
            table.uuid("invoice_line_id");
            table.uuid("product_id");
            table.decimal("quantity", 15, 4);
            table.decimal("unit_price", 15, 2);
            table.decimal("line_total", 15, 2);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_lines_company");
            table.foreign(["invoice_line_id"]).references("invoice_lines", ["id"]).name("fk_return_lines_invoice_line");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_return_lines_product");
            table.foreign(["return_id"]).references("returns", ["id"]).name("fk_return_lines_return").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("return_lines", |table| {
            table.index(["return_id"]).name("idx_return_lines_return_id");
        })
        .await?;
    tx.schema()
        .alter("return_lines", |table| {
            table.index(["product_id"]).name("idx_return_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("return_lines", |table| {
            table.index(["invoice_line_id"]).name("fk_return_lines_invoice_line");
        })
        .await?;
    tx.schema()
        .alter("return_lines", |table| {
            table.index(["company_id"]).name("fk_return_lines_company");
        })
        .await?;
    tx.schema()
        .create("return_line_allocations", |table| {
            table.uuid("id");
            table.uuid("return_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_line_allocations_company");
            table.foreign(["return_line_id"]).references("return_lines", ["id"]).name("fk_rla_return_line").cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_rla_warehouse");
        })
        .await?;
    tx.schema()
        .alter("return_line_allocations", |table| {
            table.index(["return_line_id"]).name("fk_rla_return_line");
        })
        .await?;
    tx.schema()
        .alter("return_line_allocations", |table| {
            table.index(["warehouse_id"]).name("fk_rla_warehouse");
        })
        .await?;
    tx.schema()
        .alter("return_line_allocations", |table| {
            table.index(["company_id"]).name("fk_return_line_allocations_company");
        })
        .await?;
    tx.schema()
        .create("return_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("return_number_sequence", |table| {
            table.index(["company_id"]).name("fk_return_number_sequence_company");
        })
        .await?;
    tx.schema()
        .create("return_cancelled_allocations", |table| {
            table.uuid("id");
            table.uuid("return_id");
            table.uuid("payment_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_cancelled_allocations_company");
            table.foreign(["return_id"]).references("returns", ["id"]).name("fk_return_cancelled_allocations_return").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("return_cancelled_allocations", |table| {
            table.index(["return_id"]).name("fk_return_cancelled_allocations_return");
        })
        .await?;
    tx.schema()
        .alter("return_cancelled_allocations", |table| {
            table.index(["company_id"]).name("fk_return_cancelled_allocations_company");
        })
        .await?;
    Ok(())
}
