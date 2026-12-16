use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("-- Orders: orders, order lines, allocations, number sequence and order line category snapshots.
CREATE TABLE orders (
id uuid NOT NULL,
order_number varchar(20) NOT NULL,
customer_id uuid NOT NULL,
customer_name varchar(200) NOT NULL,
customer_rif varchar(50) NOT NULL,
created_by uuid DEFAULT NULL,
created_by_name varchar(200) DEFAULT NULL,
status varchar(20) NOT NULL DEFAULT 'PENDING',
delivery_date date DEFAULT NULL,
notes varchar(1000) DEFAULT NULL,
subtotal decimal(15,2) NOT NULL DEFAULT '0.00',
invoice_id uuid DEFAULT NULL,
invoice_number varchar(20) DEFAULT NULL,
cancelled_at timestamp NULL DEFAULT NULL,
cancelled_reason varchar(500) DEFAULT NULL,
created_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
updated_at timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
company_id uuid NOT NULL DEFAULT '92000000-0000-0000-0000-000000000001',
PRIMARY KEY (id),
CONSTRAINT orders_order_number UNIQUE (order_number),
CONSTRAINT fk_orders_company FOREIGN KEY (company_id) REFERENCES companies (id),
CONSTRAINT fk_orders_customer FOREIGN KEY (customer_id) REFERENCES customers (id)
)").statement().await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["order_number"]).name("idx_orders_order_number");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]).name("idx_orders_customer_id");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["created_by"]).name("idx_orders_created_by");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["status"]).name("idx_orders_status");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["delivery_date"]).name("idx_orders_delivery_date");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["created_at"]).name("idx_orders_created_at");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["company_id"]).name("fk_orders_company");
        })
        .await?;
    tx.schema()
        .create("order_lines", |table| {
            table.uuid("id");
            table.uuid("order_id");
            table.uuid("product_id");
            table.string("product_name").length(200);
            table.string("product_code").length(50);
            table.decimal("quantity", 15, 4);
            table.decimal("unit_price", 15, 2);
            table.decimal("line_total", 15, 2);
            table.boolean("sell_by_lot").default(false);
            table.string("lot_type").length(20).nullable();
            table.integer("units_per_lot").nullable();
            table.decimal("base_quantity", 15, 4).default("1.0000");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_lines_company");
            table.foreign(["order_id"]).references("orders", ["id"]).name("fk_order_lines_order");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_order_lines_product");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["order_id"]).name("idx_order_lines_order_id");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["product_id"]).name("idx_order_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["company_id"]).name("fk_order_lines_company");
        })
        .await?;
    tx.schema()
        .create("order_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("order_number_sequence", |table| {
            table.index(["company_id"]).name("fk_order_number_sequence_company");
        })
        .await?;
    tx.schema()
        .create("order_line_allocations", |table| {
            table.uuid("id");
            table.uuid("order_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["order_line_id"]).references("order_lines", ["id"]).name("fk_ola_order_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_line_allocations_company");
        })
        .await?;
    tx.schema()
        .alter("order_line_allocations", |table| {
            table.index(["order_line_id"]).name("fk_ola_order_line");
        })
        .await?;
    tx.schema()
        .alter("order_line_allocations", |table| {
            table.index(["company_id"]).name("fk_order_line_allocations_company");
        })
        .await?;
    tx.schema()
        .create("order_line_category_snapshots", |table| {
            table.uuid("order_line_id");
            table.uuid("category_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["order_line_id"]);
            table.foreign(["order_line_id"]).references("order_lines", ["id"]).name("fk_order_line_category_snapshot_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_line_category_snapshots_company");
        })
        .await?;
    tx.schema()
        .alter("order_line_category_snapshots", |table| {
            table.index(["category_id"]).name("idx_order_line_category_snapshot_category");
        })
        .await?;
    tx.schema()
        .alter("order_line_category_snapshots", |table| {
            table.index(["company_id"]).name("fk_order_line_category_snapshots_company");
        })
        .await?;
    Ok(())
}
