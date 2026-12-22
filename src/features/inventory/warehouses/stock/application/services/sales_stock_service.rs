use std::collections::BTreeMap;
use std::fmt;

use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::exceptions::StockError;

const EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StockAllocation {
    pub warehouse_id: Uuid,
    pub product_id: Uuid,
    pub quantity: f64,
}

#[derive(Debug)]
struct StockConflict(String);

impl fmt::Display for StockConflict {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StockConflict {}

#[derive(Debug, db::FromRow)]
struct StockSnapshot {
    quantity: f64,
    reserved: f64,
}

pub struct SalesStockService;

fn qty_text(value: f64) -> String {
    format!("{value:.4}")
}

fn grouped(allocations: &[StockAllocation]) -> Result<Vec<(Uuid, Uuid, f64)>, StockError> {
    let mut totals: BTreeMap<(Uuid, Uuid), f64> = BTreeMap::new();
    for allocation in allocations {
        if allocation.quantity <= 0.0 {
            return Err(StockError::Validation(format!(
                "Allocated quantity must be greater than zero for product {} in warehouse {}",
                allocation.product_id, allocation.warehouse_id
            )));
        }
        *totals
            .entry((allocation.warehouse_id, allocation.product_id))
            .or_insert(0.0) += allocation.quantity;
    }
    Ok(totals.into_iter().map(|((w, p), q)| (w, p, q)).collect())
}

fn conflict(message: impl Into<String>) -> laravel::Error {
    laravel::Error::new(409, StockConflict(message.into()))
}

fn map_transaction_error(error: laravel::Error) -> StockError {
    if error.status().as_u16() == 409 {
        StockError::Validation(error.to_string())
    } else {
        StockError::Infrastructure(error.to_string())
    }
}

impl SalesStockService {
    pub async fn reserve(allocations: &[StockAllocation]) -> Result<(), StockError> {
        let grouped = grouped(allocations)?;
        if grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &grouped {
                Self::reserve_one(*warehouse_id, *product_id, *quantity).await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    pub async fn release(allocations: &[StockAllocation]) -> Result<(), StockError> {
        let grouped = grouped(allocations)?;
        if grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &grouped {
                Self::release_one(*warehouse_id, *product_id, *quantity).await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    pub async fn replace_reservation(
        previous: &[StockAllocation],
        next: &[StockAllocation],
    ) -> Result<(), StockError> {
        let previous_grouped = grouped(previous)?;
        let next_grouped = grouped(next)?;
        if previous_grouped.is_empty() && next_grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &previous_grouped {
                Self::release_one(*warehouse_id, *product_id, *quantity).await?;
            }
            for (warehouse_id, product_id, quantity) in &next_grouped {
                Self::reserve_one(*warehouse_id, *product_id, *quantity).await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    pub async fn consume(
        allocations: &[StockAllocation],
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> Result<(), StockError> {
        let grouped = grouped(allocations)?;
        if grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &grouped {
                Self::consume_one(
                    *warehouse_id,
                    *product_id,
                    *quantity,
                    reference_type,
                    reference_id,
                    reference_number,
                    notes,
                )
                .await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    pub async fn restore(
        allocations: &[StockAllocation],
        movement_type: &str,
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> Result<(), StockError> {
        let grouped = grouped(allocations)?;
        if grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &grouped {
                Self::change_quantity(
                    *warehouse_id,
                    *product_id,
                    *quantity,
                    true,
                    movement_type,
                    reference_type,
                    reference_id,
                    reference_number,
                    notes,
                )
                .await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    pub async fn deduct(
        allocations: &[StockAllocation],
        movement_type: &str,
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> Result<(), StockError> {
        let grouped = grouped(allocations)?;
        if grouped.is_empty() {
            return Ok(());
        }
        db::transaction(async |_| {
            for (warehouse_id, product_id, quantity) in &grouped {
                Self::change_quantity(
                    *warehouse_id,
                    *product_id,
                    *quantity,
                    false,
                    movement_type,
                    reference_type,
                    reference_id,
                    reference_number,
                    notes,
                )
                .await?;
            }
            Ok(())
        })
        .await
        .map_err(map_transaction_error)
    }

    async fn lock_stock(warehouse_id: Uuid, product_id: Uuid) -> laravel::Result<Option<StockSnapshot>> {
        db::query!(
            "SELECT quantity::double precision AS quantity, reserved::double precision AS reserved
             FROM warehouse_stock
             WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}
             FOR UPDATE"
        )
        .select_one_as()
        .await
    }

    async fn reserve_one(warehouse_id: Uuid, product_id: Uuid, quantity: f64) -> laravel::Result<()> {
        let Some(stock) = Self::lock_stock(warehouse_id, product_id).await? else {
            return Err(conflict(format!(
                "Product {product_id} has no stock record in warehouse {warehouse_id}"
            )));
        };
        let available = stock.quantity - stock.reserved;
        if available + EPSILON < quantity {
            return Err(conflict(format!(
                "Insufficient stock for product {product_id} in warehouse {warehouse_id}: available={available:.4}, requested={quantity:.4}"
            )));
        }
        let new_reserved = qty_text(stock.reserved + quantity);
        db::query!(
            "UPDATE warehouse_stock
             SET reserved = {new_reserved}::text::numeric, updated_at = CURRENT_TIMESTAMP
             WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn release_one(warehouse_id: Uuid, product_id: Uuid, quantity: f64) -> laravel::Result<()> {
        let Some(stock) = Self::lock_stock(warehouse_id, product_id).await? else {
            return Ok(());
        };
        let new_reserved = (stock.reserved - quantity).max(0.0);
        let new_reserved = qty_text(new_reserved);
        db::query!(
            "UPDATE warehouse_stock
             SET reserved = {new_reserved}::text::numeric, updated_at = CURRENT_TIMESTAMP
             WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
        )
        .update()
        .await?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn consume_one(
        warehouse_id: Uuid,
        product_id: Uuid,
        quantity: f64,
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> laravel::Result<()> {
        let Some(stock) = Self::lock_stock(warehouse_id, product_id).await? else {
            return Err(conflict(format!(
                "Product {product_id} has no stock record in warehouse {warehouse_id}"
            )));
        };
        let reserved_taken = if stock.reserved + EPSILON >= quantity {
            quantity
        } else {
            0.0
        };
        let new_quantity = stock.quantity - quantity;
        let new_reserved = (stock.reserved - reserved_taken).max(0.0);
        if new_quantity < -EPSILON || new_quantity + EPSILON < new_reserved {
            return Err(conflict(format!(
                "Insufficient stock for product {product_id} in warehouse {warehouse_id}: available={:.4}, requested={quantity:.4}",
                stock.quantity - stock.reserved
            )));
        }
        let new_quantity_text = qty_text(new_quantity.max(0.0));
        let new_reserved_text = qty_text(new_reserved);
        db::query!(
            "UPDATE warehouse_stock
             SET quantity = {new_quantity_text}::text::numeric,
                 reserved = {new_reserved_text}::text::numeric,
                 last_movement_at = CURRENT_TIMESTAMP,
                 updated_at = CURRENT_TIMESTAMP
             WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
        )
        .update()
        .await?;
        Self::insert_movement(
            warehouse_id,
            product_id,
            "SALE_EXIT",
            quantity,
            stock.quantity,
            new_quantity.max(0.0),
            reference_type,
            reference_id,
            reference_number,
            notes,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn change_quantity(
        warehouse_id: Uuid,
        product_id: Uuid,
        quantity: f64,
        adding: bool,
        movement_type: &str,
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> laravel::Result<()> {
        let existing = Self::lock_stock(warehouse_id, product_id).await?;
        let previous = existing.as_ref().map(|stock| stock.quantity).unwrap_or(0.0);
        let new_quantity = if adding { previous + quantity } else { previous - quantity };
        if new_quantity < -EPSILON {
            return Err(conflict(format!(
                "Insufficient stock for product {product_id} in warehouse {warehouse_id}: available={previous:.4}, requested={quantity:.4}"
            )));
        }
        let new_quantity = new_quantity.max(0.0);
        let new_quantity_text = qty_text(new_quantity);
        let new_reserved = existing.as_ref().map(|stock| stock.reserved).unwrap_or(0.0);
        let new_reserved_text = qty_text(new_reserved);
        if existing.is_some() {
            db::query!(
                "UPDATE warehouse_stock
                 SET quantity = {new_quantity_text}::text::numeric,
                     last_movement_at = CURRENT_TIMESTAMP,
                     updated_at = CURRENT_TIMESTAMP
                 WHERE warehouse_id = {warehouse_id} AND product_id = {product_id}"
            )
            .update()
            .await?;
        } else {
            let stock_id = Uuid::new_v4();
            db::query!(
                "INSERT INTO warehouse_stock
                 (id, warehouse_id, product_id, quantity, reserved, last_movement_at, updated_at,
                  minimum_stock, company_id)
                 VALUES ({stock_id}, {warehouse_id}, {product_id},
                         {new_quantity_text}::text::numeric, {new_reserved_text}::text::numeric,
                         CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, 0,
                         '92000000-0000-0000-0000-000000000001')"
            )
            .insert()
            .await?;
        }
        Self::insert_movement(
            warehouse_id,
            product_id,
            movement_type,
            quantity,
            previous,
            new_quantity,
            reference_type,
            reference_id,
            reference_number,
            notes,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    async fn insert_movement(
        warehouse_id: Uuid,
        product_id: Uuid,
        movement_type: &str,
        quantity: f64,
        previous_stock: f64,
        new_stock: f64,
        reference_type: &str,
        reference_id: Uuid,
        reference_number: &str,
        notes: &str,
    ) -> laravel::Result<()> {
        let movement_id = Uuid::new_v4();
        let resolved_reference_number = (!reference_number.trim().is_empty()).then_some(reference_number);
        let resolved_notes = (!notes.trim().is_empty()).then_some(notes);
        let quantity_text = qty_text(quantity);
        let previous_text = qty_text(previous_stock);
        let new_text = qty_text(new_stock);
        db::query!(
            "INSERT INTO stock_movements
             (id, warehouse_id, product_id, movement_type, quantity, previous_stock, new_stock,
              reference_type, reference_id, reference_number, notes, created_at, company_id)
             VALUES ({movement_id}, {warehouse_id}, {product_id}, {movement_type},
                     {quantity_text}::text::numeric, {previous_text}::text::numeric,
                     {new_text}::text::numeric, {reference_type}, {reference_id},
                     {resolved_reference_number}, {resolved_notes}, CURRENT_TIMESTAMP,
                     '92000000-0000-0000-0000-000000000001')"
        )
        .insert()
        .await?;
        Ok(())
    }
}
