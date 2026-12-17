use laravel::db::seeder;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use uuid::Uuid;

mod catalog;
mod finance;
mod inventory;
mod partners;
mod platform;
mod procurement;
mod sales;

pub(super) const TS: &str = "2026-01-15T09:00:00Z";
pub(super) const ISSUE_DATE: &str = "2026-01-15";
pub(super) const DUE_DATE: &str = "2026-02-14";

pub(super) fn id(key: &str) -> Uuid {
    let mut bytes = md5::compute(format!("parsun-seed:{key}").as_bytes()).0;
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

pub(super) fn dec(value: &str) -> Decimal {
    value.parse().unwrap_or_else(|_| Decimal::from(0))
}

pub(super) fn ts(value: &str) -> Timestamp {
    value.parse().unwrap_or_else(|_| TS.parse().unwrap())
}

pub(super) fn date(value: &str) -> Date {
    value.parse().unwrap_or_else(|_| ISSUE_DATE.parse().unwrap())
}

pub(super) fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).unwrap_or_else(|_| Uuid::nil())
}

pub(super) fn admin_id() -> Uuid {
    uuid(crate::seeders::default_data::ADMIN_USER_ID)
}

pub(super) fn company_id() -> Uuid {
    uuid(crate::seeders::default_data::COMPANY_ID)
}

pub(super) fn category_alimentos() -> Uuid {
    uuid("57072538-18b9-320c-be00-b1baae06de8c")
}

pub(super) fn category_bebidas() -> Uuid {
    uuid("95761824-e3ca-365d-8931-6d47edfd43da")
}

pub(super) fn price_type_detal() -> Uuid {
    id("base.price-type.detal")
}

pub(super) fn price_type_mayor() -> Uuid {
    id("base.price-type.mayor")
}

pub(super) fn product_arroz() -> Uuid {
    id("base.product.arroz")
}

pub(super) fn product_aceite() -> Uuid {
    id("base.product.aceite")
}

pub(super) fn product_refresco() -> Uuid {
    id("base.product.refresco")
}

pub(super) fn product_agua() -> Uuid {
    id("base.product.agua")
}

pub(super) fn product_combo() -> Uuid {
    id("base.product.combo")
}

pub(super) fn warehouse_main() -> Uuid {
    id("base.warehouse.main")
}

pub(super) fn warehouse_secondary() -> Uuid {
    id("base.warehouse.secondary")
}

pub(super) fn customer_estrella() -> Uuid {
    id("base.customer.estrella")
}

pub(super) fn customer_sol() -> Uuid {
    id("base.customer.sol")
}

pub(super) fn supplier_central() -> Uuid {
    id("base.supplier.central")
}

pub(super) fn supplier_caribe() -> Uuid {
    id("base.supplier.caribe")
}

pub(super) fn purchase_main() -> Uuid {
    id("base.purchase.1")
}

pub(super) fn quote_main() -> Uuid {
    id("base.quote.1")
}

pub(super) fn order_main() -> Uuid {
    id("base.order.1")
}

pub(super) fn invoice_paid() -> Uuid {
    id("base.invoice.1")
}

pub(super) fn invoice_credit() -> Uuid {
    id("base.invoice.2")
}

pub(super) fn payment_cash() -> Uuid {
    id("base.payment-method.cash")
}

pub(super) fn payment_transfer() -> Uuid {
    id("base.payment-method.transfer")
}

pub(super) fn payment_card() -> Uuid {
    id("base.payment-method.card")
}

#[seeder]
pub async fn base() -> laravel::Result<()> {
    super::default_data().await?;
    catalog::seed().await?;
    inventory::seed().await?;
    partners::seed().await?;
    procurement::seed().await?;
    sales::seed().await?;
    finance::seed().await?;
    platform::seed().await?;
    Ok(())
}
