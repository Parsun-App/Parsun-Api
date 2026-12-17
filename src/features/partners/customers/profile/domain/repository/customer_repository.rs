use std::collections::HashSet;

use uuid::Uuid;

use crate::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};

#[derive(Debug, Clone, Default)]
pub struct CustomerFilters {
    pub search: Option<String>,
    pub rif: Option<String>,
    pub kind: Option<String>,
    pub active: Option<bool>,
    pub portal_access: Option<bool>,
    pub has_active_warehouse: Option<bool>,
}

#[allow(async_fn_in_trait)]
pub trait CustomerRepository {
    async fn next_code(&self) -> Result<i64, CustomerError>;
    async fn exists_by_rif(&self, rif: &str) -> Result<bool, CustomerError>;
    async fn exists_by_rif_excluding(&self, rif: &str, exclude: Uuid) -> Result<bool, CustomerError>;
    async fn save(&self, customer: &Customer) -> Result<Customer, CustomerError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Customer>, CustomerError>;
    async fn exists_by_id(&self, id: Uuid) -> Result<bool, CustomerError>;
    async fn has_associated_records(&self, id: Uuid) -> Result<bool, CustomerError>;
    async fn ids_with_associated_records(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, CustomerError>;
    async fn list(
        &self,
        filters: &CustomerFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Customer>, i64), CustomerError>;
    async fn delete(&self, id: Uuid) -> Result<(), CustomerError>;
}

pub fn order_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> &'static str {
    let descending = order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc"));
    match (order_by.unwrap_or("legalName"), descending) {
        ("code", false) => "c.code ASC",
        ("code", true) => "c.code DESC",
        ("rif", false) => "c.rif ASC",
        ("rif", true) => "c.rif DESC",
        ("alias", false) => "c.alias ASC",
        ("alias", true) => "c.alias DESC",
        ("type", false) => "c.type ASC",
        ("type", true) => "c.type DESC",
        ("legalName", false) => "c.legal_name ASC",
        ("legalName", true) => "c.legal_name DESC",
        (_, true) => "c.legal_name DESC",
        (_, false) => "c.legal_name ASC",
    }
}
