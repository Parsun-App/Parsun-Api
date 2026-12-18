use laravel::db;

use super::{
    ISSUE_DATE, TS, admin_id, customer_estrella, customer_sol, date, dec, id, invoice_credit, invoice_paid,
    payment_card, payment_cash, payment_transfer, purchase_main, supplier_caribe, supplier_central, ts,
};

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
    let created_by = admin_id();
    let created_by_name = "Gabriel Administrator";
    let created_at = ts(TS);
    let updated_at = ts(TS);
    for (method_id, code, name, description) in [
        (payment_cash(), "CASH", "Efectivo", "Pago en efectivo"),
        (
            payment_transfer(),
            "TRANSFER",
            "Transferencia",
            "Transferencia bancaria",
        ),
        (payment_card(), "CARD", "Tarjeta", "Tarjeta de credito o debito"),
    ] {
        db::query!(
            "INSERT INTO payment_methods (id, code, name, description, is_active, created_at, updated_at)
             VALUES ({method_id}, {code}, {name}, {description}, true, {created_at}, {updated_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    let payment_id = id("base.payment.1");
    let payment_number = "PAG-2026-0001";
    let customer_id = customer_sol();
    let amount = dec("140.00");
    let method_id = payment_cash();
    let source = "PAYMENT_METHOD";
    let reference_number = "REF-001";
    let payment_date = date(ISSUE_DATE);
    let notes = "Pago factura inicial";
    let status = "APPLIED";
    let target_invoice_id = invoice_paid();
    let applied_amount = dec("140.00");
    let verified_by = admin_id();
    let verified_at = ts(TS);
    db::query!(
        "INSERT INTO payments (id, payment_number, customer_id, amount, payment_method_id, source,
                               reference_number, payment_date, notes, status, target_invoice_id, applied_amount,
                               created_by, created_by_name, created_at, updated_at, verified_by, verified_by_name,
                               verified_at)
         VALUES ({payment_id}, {payment_number}, {customer_id}, {amount}, {method_id}, {source}, {reference_number},
                 {payment_date}, {notes}, {status}, {target_invoice_id}, {applied_amount}, {created_by},
                 {created_by_name}, {created_at}, {updated_at}, {verified_by}, {created_by_name}, {verified_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let allocation_id = id("base.payment-allocation.1");
    db::query!(
        "INSERT INTO payment_allocations (id, payment_id, invoice_id, allocated_amount, created_at)
         VALUES ({allocation_id}, {payment_id}, {target_invoice_id}, {applied_amount}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("payment_number_sequence", 2).await?;

    let balance_tx_id = id("base.balance-tx.estrella");
    let balance_customer_id = customer_estrella();
    let balance_type = "INVOICES";
    let balance_amount = dec("55.00");
    let reference_type = "INVOICES";
    let reference_id = invoice_credit();
    let number = "FAC-2026-0002";
    db::query!(
        "INSERT INTO balance_transactions (id, customer_id, type, amount, reference_type, reference_id, number,
                                           reference_number, created_by, created_at)
         VALUES ({balance_tx_id}, {balance_customer_id}, {balance_type}, {balance_amount}, {reference_type},
                 {reference_id}, {number}, {number}, {created_by}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let estrella_balance_id = id("base.customer-balance.estrella");
    db::query!(
        "INSERT INTO customer_balances (id, customer_id, total_balance, created_at, updated_at)
         VALUES ({estrella_balance_id}, {balance_customer_id}, {balance_amount}, {created_at}, {updated_at})
         ON CONFLICT (customer_id) DO UPDATE SET total_balance = EXCLUDED.total_balance,
                                                 updated_at = EXCLUDED.updated_at"
    )
    .insert()
    .await?;
    let sol_balance_id = id("base.customer-balance.sol");
    let zero = dec("0.00");
    db::query!(
        "INSERT INTO customer_balances (id, customer_id, total_balance, created_at, updated_at)
         VALUES ({sol_balance_id}, {customer_id}, {zero}, {created_at}, {updated_at})
         ON CONFLICT (customer_id) DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("balance_tx_sequence", 2).await?;

    let supplier_payment_id = id("base.supplier-payment.1");
    let supplier_payment_number = "PPG-2026-0001";
    let supplier_id = supplier_central();
    let payment_amount = dec("1000.00");
    let transfer_id = payment_transfer();
    let supplier_reference = "REF-SUP-001";
    let supplier_notes = "Abono compra inicial";
    let applied = dec("1000.00");
    db::query!(
        "INSERT INTO supplier_payments (id, payment_number, supplier_id, amount, payment_method_id, source,
                                        reference_number, payment_date, notes, status, applied_amount, created_by,
                                        created_by_name, created_at, updated_at, verified_by, verified_by_name,
                                        verified_at)
         VALUES ({supplier_payment_id}, {supplier_payment_number}, {supplier_id}, {payment_amount}, {transfer_id},
                 {source}, {supplier_reference}, {payment_date}, {supplier_notes}, {status}, {applied},
                 {created_by}, {created_by_name}, {created_at}, {updated_at}, {verified_by}, {created_by_name},
                 {verified_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let supplier_allocation_id = id("base.supplier-payment-allocation.1");
    let purchase_id = purchase_main();
    db::query!(
        "INSERT INTO supplier_payment_allocations (id, payment_id, purchase_id, allocated_amount, created_at)
         VALUES ({supplier_allocation_id}, {supplier_payment_id}, {purchase_id}, {applied}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("supplier_payment_number_sequence", 2).await?;

    let advance_supplier_id = supplier_caribe();
    let advance_balance_id = id("base.supplier-balance.caribe");
    let advance_tx_id = id("base.supplier-balance-tx.caribe");
    let advance_amount = dec("150.00");
    let advance_type = "ADVANCED";
    let advance_reference_type = "SUPPLIER_PAYMENT";
    let advance_reference_id = id("base.supplier-advance.1");
    let advance_number = "PPG-2026-0002";
    db::query!(
        "INSERT INTO supplier_balances (id, supplier_id, total_balance, created_at, updated_at)
         VALUES ({advance_balance_id}, {advance_supplier_id}, {advance_amount}, {created_at}, {updated_at})
         ON CONFLICT (supplier_id) DO UPDATE SET total_balance = EXCLUDED.total_balance,
                                                 updated_at = EXCLUDED.updated_at"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO supplier_balance_transactions (id, supplier_id, type, amount, reference_type, reference_id,
                                                    number, reference_number, created_by, created_at)
         VALUES ({advance_tx_id}, {advance_supplier_id}, {advance_type}, {advance_amount},
                 {advance_reference_type}, {advance_reference_id}, {advance_number}, {advance_number},
                 {created_by}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    upsert_sequence("supplier_balance_tx_sequence", 2).await?;
    Ok(())
}
