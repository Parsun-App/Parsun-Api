use std::collections::HashSet;

use uuid::Uuid;

use crate::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};

#[derive(Debug, Clone, Default)]
pub struct SupplierFilters {
    pub search: Option<String>,
    pub kind: Option<String>,
    pub active: Option<bool>,
}

#[allow(async_fn_in_trait)]
pub trait SupplierRepository {
    async fn next_code(&self) -> Result<i64, SupplierError>;
    async fn save(&self, supplier: &Supplier) -> Result<Supplier, SupplierError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Supplier>, SupplierError>;
    async fn exists_by_id(&self, id: Uuid) -> Result<bool, SupplierError>;
    async fn delete(&self, id: Uuid) -> Result<(), SupplierError>;
    async fn has_purchases(&self, id: Uuid) -> Result<bool, SupplierError>;
    async fn ids_with_purchases(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, SupplierError>;
    async fn list(
        &self,
        filters: &SupplierFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Supplier>, i64), SupplierError>;
}

pub fn order_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> &'static str {
    let descending = order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc"));
    match (order_by.unwrap_or("legalName"), descending) {
        ("code", false) => "s.code ASC",
        ("code", true) => "s.code DESC",
        ("rif", false) => "s.rif ASC",
        ("rif", true) => "s.rif DESC",
        ("alias", false) => "s.alias ASC",
        ("alias", true) => "s.alias DESC",
        ("type", false) => "s.type ASC",
        ("type", true) => "s.type DESC",
        ("legalName", false) => "s.legal_name ASC",
        ("legalName", true) => "s.legal_name DESC",
        (_, true) => "s.legal_name DESC",
        (_, false) => "s.legal_name ASC",
    }
}
