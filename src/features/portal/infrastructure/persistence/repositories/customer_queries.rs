use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{Address, Customer, CustomerProfile};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{AddressRow, CustomerProfileRow, CustomerRow};

const CUSTOMER_SELECT: &str = "c.id, c.legal_name, c.rif, c.alias,
    (SELECT ce.email FROM customer_emails ce WHERE ce.customer_id = c.id ORDER BY ce.email LIMIT 1) AS email,
    c.portal_password, c.active, c.portal_access, c.price_type_id,
    to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at";

fn to_domain(row: CustomerRow) -> Customer {
    Customer {
        id: row.id,
        legal_name: row.legal_name,
        rif: row.rif,
        alias: row.alias,
        email: row.email,
        portal_password: row.portal_password,
        active: row.active,
        portal_access: row.portal_access,
        price_type_id: row.price_type_id,
        payment_type: None,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

pub async fn find_customer_by_rif(rif: &str) -> Result<Option<Customer>, PortalError> {
    let row: Option<CustomerRow> = db::query!(
        "SELECT c.id, c.legal_name, c.rif, c.alias,
                (SELECT ce.email FROM customer_emails ce WHERE ce.customer_id = c.id ORDER BY ce.email LIMIT 1) AS email,
                c.portal_password, c.active, c.portal_access, c.price_type_id,
                to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
         FROM customers c
         WHERE c.rif = {rif} AND c.active = true AND c.portal_access = true
         LIMIT 1"
    )
    .select_one_as()
    .await?;
    Ok(row.map(to_domain))
}

pub async fn find_customer_by_id(id: Uuid) -> Result<Option<Customer>, PortalError> {
    let row: Option<CustomerRow> = db::query!(
        "SELECT c.id, c.legal_name, c.rif, c.alias,
                (SELECT ce.email FROM customer_emails ce WHERE ce.customer_id = c.id ORDER BY ce.email LIMIT 1) AS email,
                c.portal_password, c.active, c.portal_access, c.price_type_id,
                to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
         FROM customers c
         WHERE c.id = {id}"
    )
    .select_one_as()
    .await?;
    Ok(row.map(to_domain))
}

pub async fn update_customer_password(id: Uuid, hashed: &str) -> Result<(), PortalError> {
    db::query!("UPDATE customers SET portal_password = {hashed}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}")
        .update()
        .await?;
    Ok(())
}

pub async fn find_customer_profile(id: Uuid) -> Result<Option<CustomerProfile>, PortalError> {
    let row: Option<CustomerProfileRow> = db::query!(
        "SELECT c.id, c.code, c.legal_name, c.type AS kind, c.rif, c.alias,
                c.credit_days, c.credit_limit, COALESCE(b.total_balance, 0) AS current_balance,
                c.active, c.portal_access, c.price_type_id, c.notes
         FROM customers c
         LEFT JOIN customer_balances b ON b.customer_id = c.id
         WHERE c.id = {id}"
    )
    .select_one_as()
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let emails: Vec<String> = db::query!("SELECT email FROM customer_emails WHERE customer_id = {id} ORDER BY email")
        .select_as::<String>()
        .await?;
    let phones: Vec<String> = db::query!("SELECT phone FROM customer_phones WHERE customer_id = {id} ORDER BY phone")
        .select_as::<String>()
        .await?;
    let address_rows: Vec<AddressRow> =
        db::query!("SELECT id, customer_id, address, billing, active FROM customer_addresses WHERE customer_id = {id}")
            .select_as()
            .await?;
    let addresses = address_rows
        .into_iter()
        .map(|address| Address {
            id: address.id,
            customer_id: address.customer_id,
            address: address.address,
            billing: address.billing,
            active: address.active,
        })
        .collect();
    let payment_type = if row.credit_limit > Decimal::from(0) {
        "CREDIT".to_owned()
    } else {
        "CASH".to_owned()
    };
    Ok(Some(CustomerProfile {
        id: row.id,
        code: row.code,
        legal_name: row.legal_name,
        kind: row.kind,
        rif: row.rif,
        alias: row.alias,
        payment_type,
        credit_days: row.credit_days,
        credit_limit: row.credit_limit,
        current_balance: row.current_balance,
        active: row.active,
        portal_access: row.portal_access,
        price_type_id: row.price_type_id,
        notes: row.notes,
        emails,
        phones,
        addresses,
    }))
}

pub async fn customer_name(customer_id: Uuid) -> Result<String, PortalError> {
    let name: Option<String> = db::query!("SELECT legal_name FROM customers WHERE id = {customer_id}")
        .scalar::<String>()
        .await?;
    Ok(name.unwrap_or_else(|| "Cliente".to_owned()))
}

pub async fn customer_balance(customer_id: Uuid) -> Result<Decimal, PortalError> {
    let total: Option<Decimal> =
        db::query!("SELECT total_balance FROM customer_balances WHERE customer_id = {customer_id}")
            .scalar::<Decimal>()
            .await?;
    Ok(total.unwrap_or_else(|| Decimal::from(0)))
}

pub async fn customer_credit(customer_id: Uuid) -> Result<(Decimal, Decimal), PortalError> {
    #[derive(Debug, db::FromRow)]
    struct CreditRow {
        credit_limit: Decimal,
        balance: Decimal,
    }
    let row: Option<CreditRow> = db::query!(
        "SELECT c.credit_limit, COALESCE(b.total_balance, 0) AS balance
         FROM customers c
         LEFT JOIN customer_balances b ON b.customer_id = c.id
         WHERE c.id = {customer_id}"
    )
    .select_one_as()
    .await?;
    match row {
        Some(row) => {
            let available = row.credit_limit.clone() - row.balance;
            Ok((
                row.credit_limit,
                if available < Decimal::from(0) {
                    Decimal::from(0)
                } else {
                    available
                },
            ))
        }
        None => Ok((Decimal::from(0), Decimal::from(0))),
    }
}

#[allow(dead_code)]
fn _columns() -> &'static str {
    CUSTOMER_SELECT
}
