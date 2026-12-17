use uuid::Uuid;

use crate::features::sales::invoices::invoices::domain::{
    entity::invoice::{Invoice, InvoiceListFilters, InvoiceListProjection},
    exceptions::InvoiceError,
};

#[allow(async_fn_in_trait)]
pub trait InvoiceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Invoice>, InvoiceError>;
    async fn save(&self, invoice: &Invoice) -> Result<Invoice, InvoiceError>;
    async fn delete_by_id(&self, id: Uuid) -> Result<(), InvoiceError>;
    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, InvoiceError>;
    async fn find_page(
        &self,
        filters: &InvoiceListFilters,
    ) -> Result<(Vec<InvoiceListProjection>, i64), InvoiceError>;
}
