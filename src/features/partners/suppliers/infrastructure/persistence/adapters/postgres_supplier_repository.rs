use std::collections::HashSet;

use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use crate::features::partners::suppliers::domain::entity::supplier_address::SupplierAddress;
use crate::features::partners::suppliers::domain::entity::supplier_email::SupplierEmail;
use crate::features::partners::suppliers::domain::entity::supplier_phone::SupplierPhone;
use crate::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};

#[derive(Debug, db::FromRow)]
struct SupplierRow {
    id: Uuid,
    code: i64,
    legal_name: String,
    alias: String,
    kind: String,
    rif: String,
    credit_days: i32,
    credit_limit: laravel::numeric::Decimal,
    notes: Option<String>,
    active: bool,
    created_at: String,
    updated_at: String,
}

impl SupplierRow {
    fn into_domain(self) -> Result<Supplier, SupplierError> {
        Supplier::reconstitute(
            self.id,
            self.code,
            self.legal_name,
            self.kind,
            self.rif,
            self.alias,
            self.credit_days,
            self.credit_limit,
            self.notes,
            self.active,
            self.created_at,
            self.updated_at,
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
    }
}

#[derive(Debug, db::FromRow)]
struct EmailRow {
    id: Uuid,
    supplier_id: Uuid,
    email: String,
}

#[derive(Debug, db::FromRow)]
struct PhoneRow {
    id: Uuid,
    supplier_id: Uuid,
    phone: String,
}

#[derive(Debug, db::FromRow)]
struct AddressRow {
    id: Uuid,
    supplier_id: Uuid,
    address: String,
    billing: bool,
    active: bool,
    created_at: String,
}

#[derive(Clone, Default)]
pub struct PostgresSupplierRepository;

impl PostgresSupplierRepository {
    pub fn new() -> Self {
        Self
    }
}

impl SupplierRepository for PostgresSupplierRepository {
    async fn next_code(&self) -> Result<i64, SupplierError> {
        let next: i64 = db::query!("SELECT COALESCE(MAX(code), 0) + 1 FROM suppliers")
            .scalar::<i64>()
            .await?
            .unwrap_or(1);
        Ok(next)
    }

    async fn save(&self, supplier: &Supplier) -> Result<Supplier, SupplierError> {
        let id = supplier.id;
        let code = supplier.code;
        let legal_name = supplier.legal_name.as_str();
        let alias = supplier.alias.as_str();
        let kind = supplier.kind.as_str();
        let rif = supplier.rif.as_str();
        let credit_days = supplier.credit_days;
        let credit_limit = supplier.credit_limit.clone();
        let notes = supplier.notes.clone();
        let active = supplier.active;

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM suppliers WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);

        if exists {
            db::query!(
                "UPDATE suppliers SET legal_name = {legal_name}, alias = {alias}, type = {kind}, \
                 rif = {rif}, credit_days = {credit_days}, credit_limit = {credit_limit}, \
                 notes = {notes}, active = {active}, updated_at = CURRENT_TIMESTAMP WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO suppliers (id, code, legal_name, alias, type, rif, credit_days, \
                 credit_limit, notes, active, created_at, updated_at) \
                 VALUES ({id}, {code}, {legal_name}, {alias}, {kind}, {rif}, {credit_days}, \
                 {credit_limit}, {notes}, {active}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!("DELETE FROM supplier_emails WHERE supplier_id = {id}")
            .delete()
            .await?;
        for email in &supplier.emails {
            let email_id = email.id;
            let email_value = email.email.as_str();
            db::query!("INSERT INTO supplier_emails (id, supplier_id, email) VALUES ({email_id}, {id}, {email_value})")
                .insert()
                .await?;
        }

        db::query!("DELETE FROM supplier_phones WHERE supplier_id = {id}")
            .delete()
            .await?;
        for phone in &supplier.phones {
            let phone_id = phone.id;
            let phone_value = phone.phone.as_str();
            db::query!("INSERT INTO supplier_phones (id, supplier_id, phone) VALUES ({phone_id}, {id}, {phone_value})")
                .insert()
                .await?;
        }

        db::query!("DELETE FROM supplier_addresses WHERE supplier_id = {id}")
            .delete()
            .await?;
        for address in &supplier.addresses {
            let address_id = address.id;
            let address_value = address.address.as_str();
            let billing = address.billing;
            let address_active = address.active;
            db::query!(
                "INSERT INTO supplier_addresses (id, supplier_id, address, billing, active, created_at) \
                 VALUES ({address_id}, {id}, {address_value}, {billing}, {address_active}, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| SupplierError::Infrastructure("Unable to save supplier".into()))
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, SupplierError> {
        let row: Option<SupplierRow> = db::query!(
            "SELECT s.id, s.code, s.legal_name, s.alias, s.type AS kind, s.rif, s.credit_days, \
                    s.credit_limit, s.notes, s.active, \
                    to_char(s.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, \
                    to_char(s.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at \
             FROM suppliers s WHERE s.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let mut supplier = row.into_domain()?;

        let emails: Vec<EmailRow> =
            db::query!("SELECT id, supplier_id, email FROM supplier_emails WHERE supplier_id = {id}")
                .select_as()
                .await?;
        supplier.emails = emails
            .into_iter()
            .map(|row| SupplierEmail {
                id: row.id,
                supplier_id: row.supplier_id,
                email: row.email,
            })
            .collect();

        let phones: Vec<PhoneRow> =
            db::query!("SELECT id, supplier_id, phone FROM supplier_phones WHERE supplier_id = {id}")
                .select_as()
                .await?;
        supplier.phones = phones
            .into_iter()
            .map(|row| SupplierPhone {
                id: row.id,
                supplier_id: row.supplier_id,
                phone: row.phone,
            })
            .collect();

        let addresses: Vec<AddressRow> = db::query!(
            "SELECT id, supplier_id, address, billing, active, \
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at \
             FROM supplier_addresses WHERE supplier_id = {id} \
             ORDER BY billing DESC, created_at ASC, id ASC"
        )
        .select_as()
        .await?;
        supplier.addresses = addresses
            .into_iter()
            .map(|row| SupplierAddress {
                id: row.id,
                supplier_id: row.supplier_id,
                address: row.address,
                billing: row.billing,
                active: row.active,
                created_at: row.created_at,
            })
            .collect();

        Ok(Some(supplier))
    }

    async fn exists_by_id(&self, id: Uuid) -> Result<bool, SupplierError> {
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM suppliers WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(exists)
    }

    async fn delete(&self, id: Uuid) -> Result<(), SupplierError> {
        db::query!("DELETE FROM suppliers WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn has_purchases(&self, id: Uuid) -> Result<bool, SupplierError> {
        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM purchases WHERE supplier_id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        Ok(exists)
    }

    async fn ids_with_purchases(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, SupplierError> {
        let mut result = HashSet::new();
        for id in ids {
            if self.has_purchases(*id).await? {
                result.insert(*id);
            }
        }
        Ok(result)
    }

    async fn list(
        &self,
        filters: &SupplierFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Supplier>, i64), SupplierError> {
        let search = filters.search.clone();
        let search_order = if search.is_some() {
            "CASE WHEN s.legal_name ILIKE $1 || '%' OR s.rif ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let kind = filters.kind.clone();
        let active = filters.active;
        let where_sql = "WHERE ($1::text IS NULL OR s.legal_name ILIKE '%' || $1 || '%' OR s.rif ILIKE '%' || $1 || '%') \
            AND ($2::text IS NULL OR s.type = $2) \
            AND ($3::boolean IS NULL OR s.active = $3)";
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM suppliers s {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(kind.clone())
            .bind(active)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT s.id, s.code, s.legal_name, s.alias, s.type AS kind, s.rif, s.credit_days, \
                    s.credit_limit, s.notes, s.active, \
                    to_char(s.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, \
                    to_char(s.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at \
             FROM suppliers s {where_sql} ORDER BY {search_order}{order} LIMIT $4 OFFSET $5"
        );
        let rows: Vec<SupplierRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(kind)
            .bind(active)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let mut suppliers = Vec::with_capacity(rows.len());
        for row in rows {
            suppliers.push(row.into_domain()?);
        }
        Ok((suppliers, total))
    }
}
