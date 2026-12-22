use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::{InvoiceBalance, Payment, PaymentMethod, PaymentSplit, PaymentTarget};
use crate::features::portal::application::domain::repository::PaymentRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::payment_queries;

impl PaymentRepository for PostgresPortalRepository {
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
    ) -> Result<(Vec<Payment>, i64), PortalError> {
        payment_queries::list_payments(
            customer_id,
            date_from,
            date_to,
            payment_type,
            status,
            search,
            order_by,
            order_dir,
            page,
            size,
        )
        .await
    }

    async fn list_all_payments(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        payment_type: Option<&str>,
        status: Option<&str>,
    ) -> Result<Vec<Payment>, PortalError> {
        payment_queries::list_all_payments(customer_id, date_from, date_to, payment_type, status).await
    }

    async fn find_payment_by_id(&self, id: Uuid) -> Result<Option<Payment>, PortalError> {
        payment_queries::find_payment_by_id(id).await
    }

    async fn next_payment_number(&self, year: i32, payment_date: &str) -> Result<i32, PortalError> {
        payment_queries::next_payment_number(year, payment_date).await
    }

    async fn insert_payment(&self, payment: &Payment) -> Result<Payment, PortalError> {
        payment_queries::insert_payment(payment).await
    }

    async fn insert_payment_targets(&self, targets: &[PaymentTarget]) -> Result<(), PortalError> {
        payment_queries::insert_payment_targets(targets).await
    }

    async fn insert_payment_splits(&self, splits: &[PaymentSplit]) -> Result<(), PortalError> {
        payment_queries::insert_payment_splits(splits).await
    }

    async fn find_payment_splits(&self, payment_id: Uuid) -> Result<Vec<PaymentSplit>, PortalError> {
        payment_queries::find_payment_splits(payment_id).await
    }

    async fn list_pending_payments(
        &self,
        customer_id: Uuid,
        invoice_id: Option<Uuid>,
    ) -> Result<Vec<Payment>, PortalError> {
        payment_queries::list_pending_payments(customer_id, invoice_id).await
    }

    async fn unpaid_invoice_balances(&self, customer_id: Uuid) -> Result<Vec<InvoiceBalance>, PortalError> {
        payment_queries::unpaid_invoice_balances(customer_id).await
    }

    async fn list_payment_methods(&self) -> Result<Vec<PaymentMethod>, PortalError> {
        payment_queries::list_payment_methods().await
    }

    async fn consume_customer_balance(
        &self,
        customer_id: Uuid,
        amount: laravel::numeric::Decimal,
        invoice_id: Option<Uuid>,
        invoice_number: Option<String>,
    ) -> Result<(), PortalError> {
        payment_queries::consume_customer_balance(customer_id, amount, invoice_id, invoice_number).await
    }

    async fn allocate_payment(
        &self,
        payment_id: Uuid,
        invoice_id: Uuid,
        amount: laravel::numeric::Decimal,
    ) -> Result<(), PortalError> {
        payment_queries::allocate_payment(payment_id, invoice_id, amount).await
    }

    async fn recalculate_invoice_status(&self, invoice_id: Uuid) -> Result<(), PortalError> {
        payment_queries::recalculate_invoice_status(invoice_id).await
    }
}
