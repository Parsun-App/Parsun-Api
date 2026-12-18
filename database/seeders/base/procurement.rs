use laravel::db;
use uuid::Uuid;

use super::{
    DUE_DATE, ISSUE_DATE, TS, admin_id, date, dec, id, product_aceite, product_agua, product_arroz, product_refresco,
    purchase_main, supplier_central, ts, warehouse_main,
};

async fn insert_purchase_line(
    key: &str,
    product_id: Uuid,
    name: &str,
    code: &str,
    quantity: &str,
    unit_cost: &str,
    line_total: &str,
    warehouse_id: Uuid,
) -> laravel::Result<()> {
    let line_id = id(&format!("base.purchase-line.{key}"));
    let allocation_id = id(&format!("base.purchase-allocation.{key}"));
    let purchase_id = purchase_main();
    let quantity_value = dec(quantity);
    let unit_cost_value = dec(unit_cost);
    let line_total_value = dec(line_total);
    let base_quantity = quantity_value.clone();
    db::query!(
        "INSERT INTO purchase_lines (id, purchase_id, product_id, product_name, product_code, quantity,
                                     unit_cost, line_total, sell_by_lot, base_quantity)
         VALUES ({line_id}, {purchase_id}, {product_id}, {name}, {code}, {quantity_value}, {unit_cost_value},
                 {line_total_value}, false, {base_quantity})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let allocated = quantity_value;
    db::query!(
        "INSERT INTO purchase_line_allocations (id, purchase_line_id, warehouse_id, quantity)
         VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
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
    let purchase_id = purchase_main();
    let supplier_id = supplier_central();
    let supplier_name = "Distribuidora Central, C.A.";
    let supplier_rif = "J-40123456-8";
    let created_by = admin_id();
    let created_by_name = "Gabriel Administrator";
    let purchase_number = "COMP-2026-0001";
    let status = "PARTIALLY_PAID";
    let payment_type = "CREDIT";
    let notes = "Compra inicial de inventario";
    let subtotal = dec("2750.00");
    let returned_total = dec("42.50");
    let return_status = "PARTIAL_RETURN";
    let issue_date = date(ISSUE_DATE);
    let due_date = date(DUE_DATE);
    let confirmed_at = ts(TS);
    let created_at = ts(TS);
    let updated_at = ts(TS);
    db::query!(
        "INSERT INTO purchases (id, purchase_number, supplier_id, supplier_name, supplier_rif, created_by,
                                created_by_name, status, payment_type, notes, subtotal, returned_total,
                                return_status, issue_date, due_date, confirmed_at, created_at, updated_at)
         VALUES ({purchase_id}, {purchase_number}, {supplier_id}, {supplier_name}, {supplier_rif}, {created_by},
                 {created_by_name}, {status}, {payment_type}, {notes}, {subtotal}, {returned_total},
                 {return_status}, {issue_date}, {due_date}, {confirmed_at}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let warehouse_id = warehouse_main();
    insert_purchase_line(
        "arroz",
        product_arroz(),
        "Arroz Premium 1kg",
        "BASE-001",
        "100.0000",
        "8.50",
        "850.00",
        warehouse_id,
    )
    .await?;
    insert_purchase_line(
        "aceite",
        product_aceite(),
        "Aceite Vegetal 1L",
        "BASE-002",
        "60.0000",
        "12.00",
        "720.00",
        warehouse_id,
    )
    .await?;
    insert_purchase_line(
        "refresco",
        product_refresco(),
        "Refresco Cola 2L",
        "BASE-003",
        "80.0000",
        "9.50",
        "760.00",
        warehouse_id,
    )
    .await?;
    insert_purchase_line(
        "agua",
        product_agua(),
        "Agua Mineral 500ml",
        "BASE-004",
        "120.0000",
        "3.50",
        "420.00",
        warehouse_id,
    )
    .await?;
    upsert_sequence("purchase_number_sequence", 2).await?;

    let purchase_return_id = id("base.purchase-return.1");
    let return_number = "DEC-2026-0001";
    let return_type = "MANUAL";
    let reason = "Unidades defectuosas";
    let return_total = dec("42.50");
    db::query!(
        "INSERT INTO purchase_returns (id, return_number, purchase_id, supplier_id, return_type, reason,
                                       total, created_by, created_by_name, created_at, updated_at)
         VALUES ({purchase_return_id}, {return_number}, {purchase_id}, {supplier_id}, {return_type}, {reason},
                 {return_total}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let purchase_return_line_id = id("base.purchase-return-line.1");
    let purchase_line_id = id("base.purchase-line.arroz");
    let product_id = product_arroz();
    let return_quantity = dec("5.0000");
    let unit_cost = dec("8.50");
    let line_total = dec("42.50");
    db::query!(
        "INSERT INTO purchase_return_lines (id, return_id, purchase_line_id, product_id, quantity, unit_cost,
                                            line_total)
         VALUES ({purchase_return_line_id}, {purchase_return_id}, {purchase_line_id}, {product_id},
                 {return_quantity}, {unit_cost}, {line_total})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let allocation_id = id("base.purchase-return-allocation.1");
    let allocated = dec("5.0000");
    db::query!(
        "INSERT INTO purchase_return_line_allocations (id, purchase_return_line_id, warehouse_id, allocated)
         VALUES ({allocation_id}, {purchase_return_line_id}, {warehouse_id}, {allocated})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("purchase_return_number_sequence", 2).await?;

    let credit_note_id = id("base.purchase-credit-note.1");
    let credit_note_number = "NCC-2026-0001";
    let credit_amount = dec("42.50");
    let credit_reason = "Nota credito por devolucion";
    db::query!(
        "INSERT INTO purchase_credit_notes (id, note_number, supplier_id, purchase_id, amount, reason,
                                            created_by, created_by_name, created_at, updated_at)
         VALUES ({credit_note_id}, {credit_note_number}, {supplier_id}, {purchase_id}, {credit_amount},
                 {credit_reason}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("purchase_credit_note_number_sequence", 2).await?;

    let debit_note_id = id("base.purchase-debit-note.1");
    let debit_note_number = "NDC-2026-0001";
    let debit_amount = dec("10.00");
    let debit_reason = "Ajuste de flete";
    db::query!(
        "INSERT INTO purchase_debit_notes (id, note_number, supplier_id, purchase_id, amount, reason,
                                           created_by, created_by_name, created_at, updated_at)
         VALUES ({debit_note_id}, {debit_note_number}, {supplier_id}, {purchase_id}, {debit_amount},
                 {debit_reason}, {created_by}, {created_by_name}, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("purchase_debit_note_number_sequence", 2).await?;
    Ok(())
}
