use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::infrastructure::persistence::repositories::postgres_purchase_repository::PostgresPurchaseRepository;
use crate::features::procurement::purchases::infrastructure::persistence::repositories::postgres_purchase_number_sequence_repository::PostgresPurchaseNumberSequenceRepository;

#[derive(Clone, Default)]
pub struct PurchaseRepositoryAdapter {
    postgres_repository: PostgresPurchaseRepository,
    sequence_repository: PostgresPurchaseNumberSequenceRepository,
}

impl PurchaseRepositoryAdapter {
    pub fn new() -> Self {
        Self {
            postgres_repository: PostgresPurchaseRepository::new(),
            sequence_repository: PostgresPurchaseNumberSequenceRepository::new(),
        }
    }
}

fn num(value: f64) -> String {
    format!("{value}")
}

impl PurchaseRepository for PurchaseRepositoryAdapter {
    async fn save(&self, purchase: &Purchase) -> Result<Purchase, PurchaseError> {
        let id = purchase.id().value();
        let purchase_number = purchase.purchase_number().value().to_owned();
        let supplier_id = purchase.supplier_id();
        let supplier_name = purchase.supplier_name().to_owned();
        let supplier_rif = purchase.supplier_rif().to_owned();
        let created_by = purchase.created_by();
        let created_by_name = purchase.created_by_name().to_owned();
        let status = purchase.status().as_str().to_owned();
        let payment_type = purchase.payment_type().as_str().to_owned();
        let notes = purchase.notes().map(str::to_owned);
        let subtotal = num(purchase.subtotal());
        let returned_total = num(purchase.returned_total());
        let return_status = purchase.return_status().map(str::to_owned);
        let issue_date = purchase.issue_date().to_owned();
        let due_date = purchase.due_date().to_owned();
        let confirmed_at = purchase.confirmed_at().map(str::to_owned);
        let cancelled_at = purchase.cancelled_at().map(str::to_owned);
        let cancelled_reason = purchase.cancelled_reason().map(str::to_owned);
        let connection = db::default_connection()?;
        let sql = r#"
            INSERT INTO purchases (
                id, purchase_number, supplier_id, supplier_name, supplier_rif,
                created_by, created_by_name, status, payment_type, notes,
                subtotal, returned_total, return_status, issue_date, due_date,
                confirmed_at, cancelled_at, cancelled_reason, created_at, updated_at, company_id
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10,
                $11::text::numeric, $12::text::numeric, $13, $14::text::date, $15::text::date,
                CASE WHEN $16::text IS NULL THEN NULL WHEN $16::text = '' THEN CURRENT_TIMESTAMP ELSE $16::text::timestamp END,
                CASE WHEN $17::text IS NULL THEN NULL WHEN $17::text = '' THEN CURRENT_TIMESTAMP ELSE $17::text::timestamp END,
                $18, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, '92000000-0000-0000-0000-000000000001'
            )
            ON CONFLICT (id) DO UPDATE SET
                purchase_number = EXCLUDED.purchase_number,
                supplier_id = EXCLUDED.supplier_id,
                supplier_name = EXCLUDED.supplier_name,
                supplier_rif = EXCLUDED.supplier_rif,
                created_by = EXCLUDED.created_by,
                created_by_name = EXCLUDED.created_by_name,
                status = EXCLUDED.status,
                payment_type = EXCLUDED.payment_type,
                notes = EXCLUDED.notes,
                subtotal = EXCLUDED.subtotal,
                returned_total = EXCLUDED.returned_total,
                return_status = EXCLUDED.return_status,
                issue_date = EXCLUDED.issue_date,
                due_date = EXCLUDED.due_date,
                confirmed_at = CASE WHEN $16::text IS NULL THEN NULL WHEN $16::text = '' THEN CURRENT_TIMESTAMP ELSE $16::text::timestamp END,
                cancelled_at = CASE WHEN $17::text IS NULL THEN NULL WHEN $17::text = '' THEN CURRENT_TIMESTAMP ELSE $17::text::timestamp END,
                cancelled_reason = EXCLUDED.cancelled_reason,
                updated_at = CURRENT_TIMESTAMP
        "#;
        connection
            .query(AssertSqlSafe(sql))
            .bind(id)
            .bind(purchase_number)
            .bind(supplier_id)
            .bind(supplier_name)
            .bind(supplier_rif)
            .bind(created_by)
            .bind(created_by_name)
            .bind(status)
            .bind(payment_type)
            .bind(notes)
            .bind(subtotal)
            .bind(returned_total)
            .bind(return_status)
            .bind(issue_date)
            .bind(due_date)
            .bind(confirmed_at)
            .bind(cancelled_at)
            .bind(cancelled_reason)
            .insert()
            .await?;

        let current_ids: Vec<Uuid> = purchase.lines().iter().map(|line| line.id().value()).collect();
        if current_ids.is_empty() {
            db::query!("DELETE FROM purchase_lines WHERE purchase_id = {id}")
                .delete()
                .await?;
        } else {
            let placeholders: Vec<String> = current_ids
                .iter()
                .enumerate()
                .map(|(index, _)| format!("${}", index + 2))
                .collect();
            let delete_sql = format!(
                "DELETE FROM purchase_lines WHERE purchase_id = $1 AND id NOT IN ({})",
                placeholders.join(", ")
            );
            let mut delete_query = connection.query(AssertSqlSafe(delete_sql));
            delete_query = delete_query.bind(id);
            for line_id in &current_ids {
                delete_query = delete_query.bind(*line_id);
            }
            delete_query.delete().await?;
        }

        for line in purchase.lines() {
            let line_id = line.id().value();
            let product_id = line.product_id();
            let product_name = line.product_name().to_owned();
            let product_code = line.product_code().to_owned();
            let quantity = num(line.quantity());
            let unit_cost = num(line.unit_cost());
            let line_total = num(line.line_total());
            let sell_by_lot = line.sell_by_lot();
            let lot_type = line.lot_type().map(str::to_owned);
            let units_per_lot = line.units_per_lot();
            let base_quantity = num(line.base_quantity());
            let line_sql = r#"
                INSERT INTO purchase_lines (
                    id, purchase_id, product_id, product_name, product_code,
                    quantity, unit_cost, line_total, sell_by_lot, lot_type,
                    units_per_lot, base_quantity, company_id
                ) VALUES (
                    $1, $2, $3, $4, $5, $6::text::numeric, $7::text::numeric,
                    $8::text::numeric, $9, $10, $11, $12::text::numeric,
                    '92000000-0000-0000-0000-000000000001'
                )
                ON CONFLICT (id) DO UPDATE SET
                    product_id = EXCLUDED.product_id,
                    product_name = EXCLUDED.product_name,
                    product_code = EXCLUDED.product_code,
                    quantity = EXCLUDED.quantity,
                    unit_cost = EXCLUDED.unit_cost,
                    line_total = EXCLUDED.line_total,
                    sell_by_lot = EXCLUDED.sell_by_lot,
                    lot_type = EXCLUDED.lot_type,
                    units_per_lot = EXCLUDED.units_per_lot,
                    base_quantity = EXCLUDED.base_quantity
            "#;
            connection
                .query(AssertSqlSafe(line_sql))
                .bind(line_id)
                .bind(id)
                .bind(product_id)
                .bind(product_name)
                .bind(product_code)
                .bind(quantity)
                .bind(unit_cost)
                .bind(line_total)
                .bind(sell_by_lot)
                .bind(lot_type)
                .bind(units_per_lot)
                .bind(base_quantity)
                .insert()
                .await?;

            db::query!("DELETE FROM purchase_line_allocations WHERE purchase_line_id = {line_id}")
                .delete()
                .await?;
            for allocation in line.allocations() {
                let allocation_id = allocation.id().value();
                let warehouse_id = allocation.warehouse_id();
                let allocation_quantity = num(allocation.quantity());
                db::query!(
                    "INSERT INTO purchase_line_allocations (id, purchase_line_id, warehouse_id, quantity, company_id)
                     VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocation_quantity}::text::numeric,
                             '92000000-0000-0000-0000-000000000001')"
                )
                .insert()
                .await?;
            }
        }

        self.postgres_repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| PurchaseError::Infrastructure("Unable to load saved purchase".into()))
    }

    async fn find_by_id(&self, id: PurchaseId) -> Result<Option<Purchase>, PurchaseError> {
        self.postgres_repository.find_by_id(id.value()).await
    }

    async fn find_all_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        order_by: &str,
        order_dir: &str,
    ) -> Result<Vec<(Purchase, i64)>, PurchaseError> {
        self.postgres_repository
            .find_all_with_filters(
                date_from,
                date_to,
                supplier_id,
                statuses,
                product_id,
                category_id,
                order_by,
                order_dir,
            )
            .await
    }

    async fn find_page_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        search: Option<&str>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> Result<(Vec<(Purchase, i64)>, i64), PurchaseError> {
        self.postgres_repository
            .find_page_with_filters(
                date_from,
                date_to,
                supplier_id,
                statuses,
                search,
                product_id,
                category_id,
                page,
                size,
                order_by,
                order_dir,
            )
            .await
    }

    async fn delete_by_id(&self, id: PurchaseId) -> Result<(), PurchaseError> {
        self.postgres_repository.delete_by_id(id.value()).await
    }

    async fn get_next_sequence_for_year(&self, year: i32) -> Result<i32, PurchaseError> {
        self.sequence_repository.next_value_for_year(year).await
    }

    async fn exists_by_supplier_id(&self, supplier_id: Uuid) -> Result<bool, PurchaseError> {
        self.postgres_repository.exists_by_supplier_id(supplier_id).await
    }

    async fn find_supplier_ids_with_purchases(
        &self,
        supplier_ids: &[Uuid],
    ) -> Result<Vec<Uuid>, PurchaseError> {
        self.postgres_repository
            .find_supplier_ids_with_purchases(supplier_ids)
            .await
    }
}
