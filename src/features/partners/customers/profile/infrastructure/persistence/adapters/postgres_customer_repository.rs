use std::collections::HashSet;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use crate::features::partners::customers::profile::domain::entity::customer_address::CustomerAddress;
use crate::features::partners::customers::profile::domain::entity::customer_email::CustomerEmail;
use crate::features::partners::customers::profile::domain::entity::customer_phone::CustomerPhone;
use crate::features::partners::customers::profile::domain::repository::customer_repository::{
    CustomerFilters, CustomerRepository,
};

const TS: &str = "'YYYY-MM-DD\"T\"HH24:MI:SS'";

#[derive(Debug, db::FromRow)]
struct CustomerRow {
    id: Uuid,
    code: i64,
    legal_name: String,
    kind: String,
    rif: String,
    alias: String,
    credit_days: i32,
    credit_limit: laravel::numeric::Decimal,
    active: bool,
    portal_access: bool,
    portal_password: Option<String>,
    created_at: String,
    updated_at: String,
    notes: Option<String>,
    price_type_id: Option<Uuid>,
}

impl CustomerRow {
    fn into_domain(self) -> Result<Customer, CustomerError> {
        Customer::reconstitute(
            self.id,
            self.code,
            self.legal_name,
            self.kind,
            self.rif,
            self.alias,
            self.credit_days,
            self.credit_limit,
            self.active,
            self.portal_access,
            self.portal_password,
            self.created_at,
            self.updated_at,
            Vec::new(),
            Vec::new(),
            Vec::new(),
            self.notes,
            self.price_type_id,
        )
    }
}

#[derive(Debug, db::FromRow)]
struct EmailRow {
    id: Uuid,
    customer_id: Uuid,
    email: String,
}

#[derive(Debug, db::FromRow)]
struct PhoneRow {
    id: Uuid,
    customer_id: Uuid,
    phone: String,
}

#[derive(Debug, db::FromRow)]
struct AddressRow {
    id: Uuid,
    customer_id: Uuid,
    address: String,
    billing: bool,
    active: bool,
    created_at: String,
}

#[derive(Clone, Default)]
pub struct PostgresCustomerRepository;

impl PostgresCustomerRepository {
    pub fn new() -> Self {
        Self
    }
}

fn associated_records_expression(alias: &str) -> String {
    format!(
        "(EXISTS (SELECT 1 FROM orders t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM invoices t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM quotes t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM payments t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM returns t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM credit_notes t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM debit_notes t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM balance_transactions t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM customer_balances t WHERE t.customer_id = {alias}.id) \
        OR EXISTS (SELECT 1 FROM customer_warehouse_access t WHERE t.customer_id = {alias}.id))"
    )
}

impl CustomerRepository for PostgresCustomerRepository {
    async fn next_code(&self) -> Result<i64, CustomerError> {
        let next: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM customers")
            .scalar::<i64>()
            .await?
            .unwrap_or(1);
        Ok(next)
    }

    async fn exists_by_rif(&self, rif: &str) -> Result<bool, CustomerError> {
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customers WHERE rif = {rif})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(exists)
    }

    async fn exists_by_rif_excluding(&self, rif: &str, exclude: Uuid) -> Result<bool, CustomerError> {
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customers WHERE rif = {rif} AND id <> {exclude})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(exists)
    }

    async fn save(&self, customer: &Customer) -> Result<Customer, CustomerError> {
        let id = customer.id;
        let code = customer.code;
        let legal_name = customer.legal_name.as_str();
        let kind = customer.kind.as_str();
        let rif = customer.rif.as_str();
        let alias = customer.alias.as_str();
        let credit_days = customer.credit_days;
        let credit_limit = customer.credit_limit.clone();
        let active = customer.active;
        let portal_access = customer.portal_access;
        let portal_password = customer.portal_password.clone();
        let notes = customer.notes.clone();
        let price_type_id = customer.price_type_id;

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customers WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);

        if exists {
            db::query!(
                "UPDATE customers SET legal_name = {legal_name}, type = {kind}, rif = {rif}, \
                 alias = {alias}, credit_days = {credit_days}, credit_limit = {credit_limit}, \
                 active = {active}, portal_access = {portal_access}, portal_password = {portal_password}, \
                 notes = {notes}, price_type_id = {price_type_id}, updated_at = CURRENT_TIMESTAMP \
                 WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, \
                 credit_limit, notes, price_type_id, active, portal_access, portal_password, \
                 created_at, updated_at) VALUES ({id}, {code}, {legal_name}, {kind}, {rif}, {alias}, \
                 {credit_days}, {credit_limit}, {notes}, {price_type_id}, {active}, {portal_access}, \
                 {portal_password}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!("DELETE FROM customer_emails WHERE customer_id = {id}")
            .delete()
            .await?;
        for email in &customer.emails {
            let email_id = email.id;
            let email_value = email.email.as_str();
            db::query!("INSERT INTO customer_emails (id, customer_id, email) VALUES ({email_id}, {id}, {email_value})")
                .insert()
                .await?;
        }

        db::query!("DELETE FROM customer_phones WHERE customer_id = {id}")
            .delete()
            .await?;
        for phone in &customer.phones {
            let phone_id = phone.id;
            let phone_value = phone.phone.as_str();
            db::query!("INSERT INTO customer_phones (id, customer_id, phone) VALUES ({phone_id}, {id}, {phone_value})")
                .insert()
                .await?;
        }

        db::query!("DELETE FROM customer_addresses WHERE customer_id = {id}")
            .delete()
            .await?;
        for address in &customer.addresses {
            let address_id = address.id;
            let address_value = address.address.as_str();
            let billing = address.billing;
            let address_active = address.active;
            db::query!(
                "INSERT INTO customer_addresses (id, customer_id, address, billing, active, created_at) \
                 VALUES ({address_id}, {id}, {address_value}, {billing}, {address_active}, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| CustomerError::Infrastructure("Unable to save customer".into()))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, CustomerError> {
        let row: Option<CustomerRow> = db::query!(
            "SELECT c.id, c.code, c.legal_name, c.type AS kind, c.rif, c.alias, c.credit_days, \
                    c.credit_limit, c.active, c.portal_access, c.portal_password, \
                    to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, \
                    to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at, \
                    c.notes, c.price_type_id \
             FROM customers c WHERE c.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let mut customer = row.into_domain()?;

        let emails: Vec<EmailRow> =
            db::query!("SELECT id, customer_id, email FROM customer_emails WHERE customer_id = {id}")
                .select_as()
                .await?;
        customer.emails = emails
            .into_iter()
            .map(|row| CustomerEmail {
                id: row.id,
                customer_id: row.customer_id,
                email: row.email,
            })
            .collect();

        let phones: Vec<PhoneRow> =
            db::query!("SELECT id, customer_id, phone FROM customer_phones WHERE customer_id = {id}")
                .select_as()
                .await?;
        customer.phones = phones
            .into_iter()
            .map(|row| CustomerPhone {
                id: row.id,
                customer_id: row.customer_id,
                phone: row.phone,
            })
            .collect();

        let addresses: Vec<AddressRow> = db::query!(
            "SELECT id, customer_id, address, billing, active, \
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at \
             FROM customer_addresses WHERE customer_id = {id} \
             ORDER BY billing DESC, created_at ASC, id ASC"
        )
        .select_as()
        .await?;
        customer.addresses = addresses
            .into_iter()
            .map(|row| CustomerAddress {
                id: row.id,
                customer_id: row.customer_id,
                address: row.address,
                billing: row.billing,
                active: row.active,
                created_at: row.created_at,
            })
            .collect();

        Ok(Some(customer))
    }

    async fn exists_by_id(&self, id: Uuid) -> Result<bool, CustomerError> {
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM customers WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(exists)
    }

    async fn has_associated_records(&self, id: Uuid) -> Result<bool, CustomerError> {
        let expression = associated_records_expression("c");
        let sql = format!("SELECT {expression} FROM customers c WHERE c.id = $1");
        let connection = db::default_connection()?;
        let exists: Option<bool> = connection.query(AssertSqlSafe(sql)).bind(id).scalar::<bool>().await?;
        Ok(exists.unwrap_or(false))
    }

    async fn ids_with_associated_records(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, CustomerError> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let placeholders = (1..=ids.len())
            .map(|index| format!("${index}"))
            .collect::<Vec<_>>()
            .join(", ");
        let expression = associated_records_expression("c");
        let sql = format!("SELECT c.id FROM customers c WHERE c.id IN ({placeholders}) AND {expression}");
        let connection = db::default_connection()?;
        let mut query = connection.query(AssertSqlSafe(sql));
        for id in ids {
            query = query.bind(*id);
        }
        let rows: Vec<Uuid> = query.select_as().await?;
        Ok(rows.into_iter().collect())
    }

    async fn list(
        &self,
        filters: &CustomerFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Customer>, i64), CustomerError> {
        let search = filters.search.clone();
        let search_order = if search.is_some() {
            "CASE WHEN c.legal_name ILIKE $1 || '%' OR c.alias ILIKE $1 || '%' OR c.rif ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let rif = filters.rif.clone();
        let kind = filters.kind.clone();
        let active = filters.active;
        let portal_access = filters.portal_access;
        let has_active_warehouse = filters.has_active_warehouse;
        let where_sql = "WHERE ($1::text IS NULL OR c.legal_name ILIKE '%' || $1 || '%' OR c.alias ILIKE '%' || $1 || '%' OR c.rif ILIKE '%' || $1 || '%') \
            AND ($2::text IS NULL OR c.rif ILIKE '%' || $2 || '%') \
            AND ($3::text IS NULL OR c.type = $3) \
            AND ($4::boolean IS NULL OR c.active = $4) \
            AND ($5::boolean IS NULL OR c.portal_access = $5) \
            AND ($6::boolean IS NULL OR EXISTS (SELECT 1 FROM customer_warehouse_access cwa \
                JOIN warehouses w ON w.id = cwa.warehouse_id \
                WHERE cwa.customer_id = c.id AND w.active = true))";
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM customers c {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(rif.clone())
            .bind(kind.clone())
            .bind(active)
            .bind(portal_access)
            .bind(has_active_warehouse)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        let offset = page * size;
        let rows_sql = format!(
            "SELECT c.id, c.code, c.legal_name, c.type AS kind, c.rif, c.alias, c.credit_days, \
                    c.credit_limit, c.active, c.portal_access, c.portal_password, \
                    to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, \
                    to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at, \
                    c.notes, c.price_type_id \
             FROM customers c {where_sql} ORDER BY {search_order}{order} LIMIT $7 OFFSET $8"
        );
        let rows: Vec<CustomerRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(rif)
            .bind(kind)
            .bind(active)
            .bind(portal_access)
            .bind(has_active_warehouse)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let mut customers = Vec::with_capacity(rows.len());
        for row in rows {
            customers.push(row.into_domain()?);
        }
        Ok((customers, total))
    }

    async fn delete(&self, id: Uuid) -> Result<(), CustomerError> {
        db::query!("DELETE FROM customers WHERE id = {id}").delete().await?;
        Ok(())
    }
}
