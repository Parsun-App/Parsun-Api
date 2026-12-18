use laravel::db;
use uuid::Uuid;

use super::{
    DUE_DATE, ISSUE_DATE, TS, admin_id, category_alimentos, category_bebidas, customer_estrella, customer_sol, date,
    dec, id, invoice_credit, invoice_paid, order_main, product_agua, product_arroz, product_refresco, quote_main, ts,
    warehouse_main,
};

async fn insert_quote_line(
    key: &str,
    product_id: Uuid,
    name: &str,
    code: &str,
    quantity: &str,
    unit_price: &str,
    line_total: &str,
    category_id: Uuid,
) -> laravel::Result<()> {
    let quote_id = quote_main();
    let line_id = id(&format!("base.quote-line.{key}"));
    let allocation_id = id(&format!("base.quote-allocation.{key}"));
    let quantity_value = dec(quantity);
    let unit_price_value = dec(unit_price);
    let line_total_value = dec(line_total);
    let base_quantity = quantity_value.clone();
    db::query!(
        "INSERT INTO quote_lines (id, quote_id, product_id, product_name, product_code, quantity, unit_price,
                                  line_total, sell_by_lot, base_quantity)
         VALUES ({line_id}, {quote_id}, {product_id}, {name}, {code}, {quantity_value}, {unit_price_value},
                 {line_total_value}, false, {base_quantity})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let warehouse_id = warehouse_main();
    let warehouse_name = "Almacen Principal";
    let allocated_quantity = quantity_value;
    db::query!(
        "INSERT INTO quote_allocations (id, quote_id, quote_line_id, product_id, warehouse_id, warehouse_name,
                                        allocated_quantity)
         VALUES ({allocation_id}, {quote_id}, {line_id}, {product_id}, {warehouse_id}, {warehouse_name},
                 {allocated_quantity})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO quote_line_category_snapshots (quote_line_id, category_id)
         VALUES ({line_id}, {category_id})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

async fn insert_invoice_line(
    key: &str,
    invoice_id: Uuid,
    product_id: Uuid,
    name: &str,
    code: &str,
    quantity: &str,
    unit_price: &str,
    line_total: &str,
    returned_quantity: &str,
    allocate: bool,
) -> laravel::Result<()> {
    let line_id = id(&format!("base.invoice-line.{key}"));
    let quantity_value = dec(quantity);
    let returned_value = dec(returned_quantity);
    let unit_price_value = dec(unit_price);
    let line_total_value = dec(line_total);
    let base_quantity = quantity_value.clone();
    db::query!(
        "INSERT INTO invoice_lines (id, invoice_id, product_id, product_name, product_code, quantity,
                                    returned_quantity, unit_price, line_total, sell_by_lot, base_quantity)
         VALUES ({line_id}, {invoice_id}, {product_id}, {name}, {code}, {quantity_value}, {returned_value},
                 {unit_price_value}, {line_total_value}, false, {base_quantity})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    if allocate {
        let allocation_id = id(&format!("base.invoice-allocation.{key}"));
        let warehouse_id = warehouse_main();
        let allocated = quantity_value;
        db::query!(
            "INSERT INTO invoice_line_allocations (id, invoice_line_id, warehouse_id, allocated)
             VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

async fn upsert_sequence(table: &str, next_value: i32) -> laravel::Result<()> {
    let sql = format!(
        "INSERT INTO {table} (year, next_value) VALUES (2026, $1) \
         ON CONFLICT (year) DO UPDATE SET next_value = EXCLUDED.next_value"
    );
    db::default_connection()?
        .query(laravel::db::AssertSqlSafe(sql))
        .bind(next_value)
        .insert()
        .await?;
    Ok(())
}

pub async fn seed() -> laravel::Result<()> {
    let quote_id = quote_main();
    let customer_id = customer_estrella();
    let customer_name = "Distribuidora La Estrella, C.A.";
    let customer_rif = "J-30123456-7";
    let created_by = admin_id();
    let created_by_name = "Gabriel Administrator";
    let quote_number = "COT-2026-0001";
    let status = "DRAFT";
    let expiry_date = date(DUE_DATE);
    let notes = "Cotizacion base";
    let subtotal = dec("55.00");
    let created_at = ts(TS);
    let updated_at = ts(TS);
    db::query!(
        "INSERT INTO quotes (id, quote_number, customer_id, customer_name, customer_rif, created_by,
                             created_by_name, status, expiry_date, notes, subtotal, created_at, updated_at)
         VALUES ({quote_id}, {quote_number}, {customer_id}, {customer_name}, {customer_rif}, {created_by},
                 {created_by_name}, {status}, {expiry_date}, {notes}, {subtotal}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    insert_quote_line(
        "arroz",
        product_arroz(),
        "Arroz Premium 1kg",
        "BASE-001",
        "2.0000",
        "12.50",
        "25.00",
        category_alimentos(),
    )
    .await?;
    insert_quote_line(
        "agua",
        product_agua(),
        "Agua Mineral 500ml",
        "BASE-004",
        "6.0000",
        "5.00",
        "30.00",
        category_bebidas(),
    )
    .await?;
    upsert_sequence("quote_number_sequence", 2).await?;

    let order_id = order_main();
    let order_customer_id = customer_sol();
    let order_customer_name = "Comercializadora El Sol, C.A.";
    let order_customer_rif = "J-30987654-3";
    let order_number = "PED-2026-0001";
    let order_status = "CONFIRMED";
    let delivery_date = date("2026-01-20");
    let order_notes = "Pedido base";
    let order_subtotal = dec("140.00");
    let order_invoice_id = invoice_paid();
    let order_invoice_number = "FAC-2026-0001";
    db::query!(
        "INSERT INTO orders (id, order_number, customer_id, customer_name, customer_rif, created_by,
                            created_by_name, status, delivery_date, notes, subtotal, invoice_id, invoice_number,
                            created_at, updated_at)
         VALUES ({order_id}, {order_number}, {order_customer_id}, {order_customer_name}, {order_customer_rif},
                 {created_by}, {created_by_name}, {order_status}, {delivery_date}, {order_notes}, {order_subtotal},
                 {order_invoice_id}, {order_invoice_number}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let order_line_id = id("base.order-line.1");
    let product_id = product_refresco();
    let product_name = "Refresco Cola 2L";
    let product_code = "BASE-003";
    let quantity = dec("10.0000");
    let unit_price = dec("14.00");
    let line_total = dec("140.00");
    let base_quantity = quantity.clone();
    db::query!(
        "INSERT INTO order_lines (id, order_id, product_id, product_name, product_code, quantity, unit_price,
                                 line_total, sell_by_lot, base_quantity)
         VALUES ({order_line_id}, {order_id}, {product_id}, {product_name}, {product_code}, {quantity},
                 {unit_price}, {line_total}, false, {base_quantity})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let allocation_id = id("base.order-allocation.1");
    let allocated = quantity.clone();
    let warehouse_id = warehouse_main();
    db::query!(
        "INSERT INTO order_line_allocations (id, order_line_id, warehouse_id, allocated)
         VALUES ({allocation_id}, {order_line_id}, {warehouse_id}, {allocated})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let category_id = category_bebidas();
    db::query!(
        "INSERT INTO order_line_category_snapshots (order_line_id, category_id)
         VALUES ({order_line_id}, {category_id})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("order_number_sequence", 2).await?;

    let paid_invoice_id = invoice_paid();
    let paid_number = "FAC-2026-0001";
    let paid_status = "PAID";
    let paid_payment_type = "CASH";
    let paid_notes = "Factura pagada al contado";
    let paid_subtotal = dec("140.00");
    let paid_returned_total = dec("28.00");
    let return_status = "PARTIAL";
    let issue_date = date(ISSUE_DATE);
    let due_date = date(ISSUE_DATE);
    db::query!(
        "INSERT INTO invoices (id, invoice_number, order_id, order_number, customer_id, customer_name,
                               customer_rif, created_by, created_by_name, status, payment_type, notes, subtotal,
                               returned_total, return_status, created_at, updated_at, issue_date, due_date)
         VALUES ({paid_invoice_id}, {paid_number}, {order_id}, {order_number}, {order_customer_id},
                 {order_customer_name}, {order_customer_rif}, {created_by}, {created_by_name}, {paid_status},
                 {paid_payment_type}, {paid_notes}, {paid_subtotal}, {paid_returned_total}, {return_status},
                 {created_at}, {updated_at}, {issue_date}, {due_date})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    insert_invoice_line(
        "1",
        paid_invoice_id,
        product_refresco(),
        "Refresco Cola 2L",
        "BASE-003",
        "10.0000",
        "14.00",
        "140.00",
        "2.0000",
        true,
    )
    .await?;
    db::query!(
        "INSERT INTO invoice_order_links (invoice_id, order_id)
         VALUES ({paid_invoice_id}, {order_id})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let credit_invoice_id = invoice_credit();
    let credit_number = "FAC-2026-0002";
    let credit_status = "PENDING_PAYMENT";
    let credit_payment_type = "CREDIT";
    let credit_notes = "Factura a credito";
    let credit_subtotal = dec("55.00");
    let credit_returned_total = dec("0.00");
    let credit_due_date = date(DUE_DATE);
    db::query!(
        "INSERT INTO invoices (id, invoice_number, customer_id, customer_name, customer_rif, created_by,
                               created_by_name, status, payment_type, notes, subtotal, returned_total,
                               created_at, updated_at, issue_date, due_date)
         VALUES ({credit_invoice_id}, {credit_number}, {customer_id}, {customer_name}, {customer_rif},
                 {created_by}, {created_by_name}, {credit_status}, {credit_payment_type}, {credit_notes},
                 {credit_subtotal}, {credit_returned_total}, {created_at}, {updated_at}, {issue_date},
                 {credit_due_date})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    insert_invoice_line(
        "2.arroz",
        credit_invoice_id,
        product_arroz(),
        "Arroz Premium 1kg",
        "BASE-001",
        "2.0000",
        "12.50",
        "25.00",
        "0.0000",
        true,
    )
    .await?;
    insert_invoice_line(
        "2.agua",
        credit_invoice_id,
        product_agua(),
        "Agua Mineral 500ml",
        "BASE-004",
        "6.0000",
        "5.00",
        "30.00",
        "0.0000",
        true,
    )
    .await?;
    upsert_sequence("invoice_number_sequence", 3).await?;

    let return_id = id("base.return.1");
    let return_number = "DEV-2026-0001";
    let return_type = "MANUAL";
    let reason = "Producto vencido";
    let total = dec("28.00");
    db::query!(
        "INSERT INTO returns (id, return_number, invoice_id, customer_id, return_type, reason, total,
                              created_by, created_by_name, created_at, updated_at)
         VALUES ({return_id}, {return_number}, {paid_invoice_id}, {order_customer_id}, {return_type}, {reason},
                 {total}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let return_line_id = id("base.return-line.1");
    let invoice_line_id = id("base.invoice-line.1");
    let return_quantity = dec("2.0000");
    let unit_price = dec("14.00");
    let line_total = dec("28.00");
    db::query!(
        "INSERT INTO return_lines (id, return_id, invoice_line_id, product_id, quantity, unit_price, line_total)
         VALUES ({return_line_id}, {return_id}, {invoice_line_id}, {product_id}, {return_quantity}, {unit_price},
                 {line_total})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let allocation_id = id("base.return-allocation.1");
    let allocated = return_quantity;
    db::query!(
        "INSERT INTO return_line_allocations (id, return_line_id, warehouse_id, allocated)
         VALUES ({allocation_id}, {return_line_id}, {warehouse_id}, {allocated})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("return_number_sequence", 2).await?;

    let credit_note_id = id("base.credit-note.1");
    let credit_note_number = "NCR-2026-0001";
    let credit_amount = dec("5.00");
    let credit_reason = "Ajuste de precio";
    db::query!(
        "INSERT INTO credit_notes (id, note_number, customer_id, invoice_id, amount, reason, created_by,
                                   created_by_name, created_at, updated_at)
         VALUES ({credit_note_id}, {credit_note_number}, {customer_id}, {credit_invoice_id}, {credit_amount},
                 {credit_reason}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("credit_note_number_sequence", 2).await?;

    let debit_note_id = id("base.debit-note.1");
    let debit_note_number = "NDB-2026-0001";
    let debit_amount = dec("2.00");
    let debit_reason = "Cargo por gestion";
    db::query!(
        "INSERT INTO debit_notes (id, note_number, customer_id, invoice_id, amount, reason, created_by,
                                  created_by_name, created_at, updated_at)
         VALUES ({debit_note_id}, {debit_note_number}, {customer_id}, {credit_invoice_id}, {debit_amount},
                 {debit_reason}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("debit_note_number_sequence", 2).await?;
    Ok(())
}
