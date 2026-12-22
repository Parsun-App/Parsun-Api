use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{InvoiceBalance, Payment, PaymentMethod, PaymentSplit, PaymentTarget};
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait PaymentRepository {
    async fn list_payments(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        payment_type: Option<&str>,
        status: Option<&str>,
        search: Option<&str>,
        order_by: Option<&str>,
        order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Payment>, i64), PortalError>;
    async fn list_all_payments(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        payment_type: Option<&str>,
        status: Option<&str>,
    ) -> Result<Vec<Payment>, PortalError>;
    async fn find_payment_by_id(&self, id: Uuid) -> Result<Option<Payment>, PortalError>;
    async fn next_payment_number(&self, year: i32, payment_date: &str) -> Result<i32, PortalError>;
    async fn insert_payment(&self, payment: &Payment) -> Result<Payment, PortalError>;
    async fn insert_payment_targets(&self, targets: &[PaymentTarget]) -> Result<(), PortalError>;
    async fn insert_payment_splits(&self, splits: &[PaymentSplit]) -> Result<(), PortalError>;
    async fn find_payment_splits(&self, payment_id: Uuid) -> Result<Vec<PaymentSplit>, PortalError>;
    async fn list_pending_payments(
        &self,
        customer_id: Uuid,
        invoice_id: Option<Uuid>,
    ) -> Result<Vec<Payment>, PortalError>;
    async fn unpaid_invoice_balances(&self, customer_id: Uuid) -> Result<Vec<InvoiceBalance>, PortalError>;
    async fn list_payment_methods(&self) -> Result<Vec<PaymentMethod>, PortalError>;
    async fn consume_customer_balance(
        &self,
        customer_id: Uuid,
        amount: Decimal,
        invoice_id: Option<Uuid>,
        invoice_number: Option<String>,
    ) -> Result<(), PortalError>;
    async fn allocate_payment(&self, payment_id: Uuid, invoice_id: Uuid, amount: Decimal) -> Result<(), PortalError>;
    async fn recalculate_invoice_status(&self, invoice_id: Uuid) -> Result<(), PortalError>;
}
