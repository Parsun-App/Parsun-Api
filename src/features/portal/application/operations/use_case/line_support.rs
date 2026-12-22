use std::time::{SystemTime, UNIX_EPOCH};

use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::StockAllocation;
use crate::features::portal::application::domain::entity::{Order, OrderLine, Quote, QuoteLine};
use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub fn current_year() -> i32 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0) as i64;
    let days = seconds / 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (if month <= 2 { y + 1 } else { y }) as i32
}

pub fn zero() -> Decimal {
    Decimal::from(0)
}

pub fn normalize_status_filter(value: Option<&str>) -> Option<String> {
    let items: Vec<&str> = value?
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .collect();
    if items.is_empty() {
        None
    } else {
        Some(items.join(","))
    }
}

pub fn validate_notes(notes: Option<&str>) -> Result<(), PortalError> {
    if let Some(value) = notes {
        if value.chars().count() > 1000 {
            return Err(PortalError::Validation("Notes must be at most 1000 characters".into()));
        }
    }
    Ok(())
}

pub fn portal_order_allocations(order: &Order) -> Vec<StockAllocation> {
    order
        .lines
        .iter()
        .flat_map(|line| {
            line.allocations.iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id,
                product_id: line.product_id,
                quantity: allocation.allocated.to_f64().unwrap_or(0.0),
            })
        })
        .collect()
}

pub fn portal_quote_allocations(quote: &Quote) -> Vec<StockAllocation> {
    quote
        .lines
        .iter()
        .flat_map(|line| {
            line.allocations.iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id,
                product_id: line.product_id,
                quantity: allocation.allocated_quantity.to_f64().unwrap_or(0.0),
            })
        })
        .collect()
}

pub async fn build_order_lines<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    raw_lines: Vec<(Option<Uuid>, Option<Decimal>, Option<Decimal>)>,
) -> Result<Vec<OrderLine>, PortalError> {
    if raw_lines.is_empty() {
        return Err(PortalError::Validation("At least one order line is required".into()));
    }
    let mut lines = Vec::with_capacity(raw_lines.len());
    for (product_id, quantity, unit_price) in raw_lines {
        let product_id = product_id.ok_or_else(|| PortalError::Validation("Product is required".into()))?;
        let quantity = quantity.ok_or_else(|| PortalError::Validation("Quantity is required".into()))?;
        let unit_price = unit_price.ok_or_else(|| PortalError::Validation("Unit price is required".into()))?;
        if quantity <= zero() {
            return Err(PortalError::Validation("Quantity must be greater than zero".into()));
        }
        if unit_price <= zero() {
            return Err(PortalError::Validation("Unit price must be greater than zero".into()));
        }
        PortalAuthorizationService::require_product_access(repository, customer_id, product_id).await?;
        let product = repository
            .find_product_for_order(product_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Product not found: {product_id}")))?;
        let base_quantity = if product.sell_by_lot {
            match product.units_per_lot {
                Some(units) => quantity.clone() * Decimal::from(units as i64),
                None => quantity.clone(),
            }
        } else {
            quantity.clone()
        };
        let line_total = quantity.clone() * unit_price.clone();
        lines.push(OrderLine {
            id: Uuid::new_v4(),
            product_id,
            product_name: product.name,
            product_code: product.code,
            category_id: product.category_id,
            quantity,
            unit_price,
            line_total,
            sell_by_lot: product.sell_by_lot,
            lot_type: product.lot_type,
            units_per_lot: product.units_per_lot,
            base_quantity,
            allocations: Vec::new(),
        });
    }
    Ok(lines)
}

pub async fn build_quote_lines<R: PortalRepository>(
    repository: &R,
    customer_id: Uuid,
    raw_lines: Vec<(Option<Uuid>, Option<Decimal>, Option<Decimal>)>,
) -> Result<Vec<QuoteLine>, PortalError> {
    if raw_lines.is_empty() {
        return Err(PortalError::Validation("At least one quote line is required".into()));
    }
    let mut lines = Vec::with_capacity(raw_lines.len());
    for (product_id, quantity, unit_price) in raw_lines {
        let product_id = product_id.ok_or_else(|| PortalError::Validation("Product is required".into()))?;
        let quantity = quantity.ok_or_else(|| PortalError::Validation("Quantity is required".into()))?;
        let unit_price = unit_price.ok_or_else(|| PortalError::Validation("Unit price is required".into()))?;
        if quantity <= zero() {
            return Err(PortalError::Validation("Quantity must be greater than zero".into()));
        }
        if unit_price <= zero() {
            return Err(PortalError::Validation("Unit price must be greater than zero".into()));
        }
        PortalAuthorizationService::require_product_access(repository, customer_id, product_id).await?;
        let product = repository
            .find_product_for_order(product_id)
            .await?
            .ok_or_else(|| PortalError::Validation(format!("Product not found: {product_id}")))?;
        let base_quantity = if product.sell_by_lot {
            match product.units_per_lot {
                Some(units) => quantity.clone() * Decimal::from(units as i64),
                None => quantity.clone(),
            }
        } else {
            quantity.clone()
        };
        let line_total = quantity.clone() * unit_price.clone();
        lines.push(QuoteLine {
            id: Uuid::new_v4(),
            product_id,
            product_name: product.name,
            product_code: product.code,
            category_id: product.category_id,
            quantity,
            unit_price,
            line_total,
            sell_by_lot: product.sell_by_lot,
            lot_type: product.lot_type,
            units_per_lot: product.units_per_lot,
            base_quantity,
            allocations: Vec::new(),
            warehouse_stocks: Vec::new(),
        });
    }
    Ok(lines)
}
