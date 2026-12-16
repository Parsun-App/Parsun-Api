use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm")
        .statement()
        .await?;

    for statement in [
        "CREATE INDEX IF NOT EXISTS idx_products_name_trgm ON products USING gin (name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_products_code_trgm ON products USING gin (code gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_customers_legal_name_trgm ON customers USING gin (legal_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_customers_rif_trgm ON customers USING gin (rif gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_suppliers_legal_name_trgm ON suppliers USING gin (legal_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_suppliers_rif_trgm ON suppliers USING gin (rif gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_invoices_number_trgm ON invoices USING gin (invoice_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_invoices_customer_name_trgm ON invoices USING gin (customer_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_orders_number_trgm ON orders USING gin (order_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_orders_customer_name_trgm ON orders USING gin (customer_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_quotes_number_trgm ON quotes USING gin (quote_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_quotes_customer_name_trgm ON quotes USING gin (customer_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_purchases_number_trgm ON purchases USING gin (purchase_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_payments_number_trgm ON payments USING gin (payment_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_supplier_payments_number_trgm ON supplier_payments USING gin (payment_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_users_user_name_trgm ON users USING gin (user_name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_users_email_trgm ON users USING gin (email gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_warehouses_name_trgm ON warehouses USING gin (name gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_warehouses_code_trgm ON warehouses USING gin (code gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_invoices_customer_rif_trgm ON invoices USING gin (customer_rif gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_quotes_customer_rif_trgm ON quotes USING gin (customer_rif gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_returns_number_trgm ON returns USING gin (return_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_credit_notes_number_trgm ON credit_notes USING gin (note_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_debit_notes_number_trgm ON debit_notes USING gin (note_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_purchase_returns_number_trgm ON purchase_returns USING gin (return_number gin_trgm_ops)",
        "CREATE INDEX IF NOT EXISTS idx_sm_warehouse_created ON stock_movements (warehouse_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_sm_product_created ON stock_movements (product_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_notifications_user_created ON notifications (user_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_notifications_customer_created ON notifications (customer_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_invoices_customer_created ON invoices (customer_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_orders_customer_created ON orders (customer_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_quotes_customer_created ON quotes (customer_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_payments_customer_created ON payments (customer_id, created_at DESC)",
        "CREATE INDEX IF NOT EXISTS idx_supplier_payments_supplier_created ON supplier_payments (supplier_id, created_at DESC)",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
