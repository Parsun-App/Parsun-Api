use std::sync::{Arc, Mutex};

use app::features::sales::invoices::invoices::domain::{
    entity::invoice::{Invoice, InvoiceListFilters, InvoiceListProjection},
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};
use uuid::Uuid;

#[derive(Clone, Default)]
pub(crate) struct FakeInvoiceRepository {
    invoices: Arc<Mutex<Vec<Invoice>>>,
    last_filters: Arc<Mutex<Option<InvoiceListFilters>>>,
    next_sequence: Arc<Mutex<i32>>,
    deleted: Arc<Mutex<Vec<Uuid>>>,
}

impl FakeInvoiceRepository {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn with(invoices: Vec<Invoice>) -> Self {
        Self {
            invoices: Arc::new(Mutex::new(invoices)),
            ..Self::default()
        }
    }

    pub(crate) fn last_filters(&self) -> Option<InvoiceListFilters> {
        self.last_filters.lock().expect("lock").clone()
    }

    pub(crate) fn deleted_ids(&self) -> Vec<Uuid> {
        self.deleted.lock().expect("lock").clone()
    }

    pub(crate) fn stored(&self) -> Vec<Invoice> {
        self.invoices.lock().expect("lock").clone()
    }
}

impl InvoiceRepository for FakeInvoiceRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Invoice>, InvoiceError> {
        Ok(self
            .invoices
            .lock()
            .expect("lock")
            .iter()
            .find(|invoice| invoice.id() == id)
            .cloned())
    }

    async fn save(&self, invoice: &Invoice) -> Result<Invoice, InvoiceError> {
        let mut invoices = self.invoices.lock().expect("lock");
        match invoices.iter_mut().find(|stored| stored.id() == invoice.id()) {
            Some(stored) => *stored = invoice.clone(),
            None => invoices.push(invoice.clone()),
        }
        Ok(invoice.clone())
    }

    async fn delete_by_id(&self, id: Uuid) -> Result<(), InvoiceError> {
        self.deleted.lock().expect("lock").push(id);
        self.invoices.lock().expect("lock").retain(|invoice| invoice.id() != id);
        Ok(())
    }

    async fn next_sequence_for_year(&self, _year: i32) -> Result<i32, InvoiceError> {
        let mut sequence = self.next_sequence.lock().expect("lock");
        *sequence += 1;
        Ok(*sequence)
    }

    async fn find_page(&self, filters: &InvoiceListFilters) -> Result<(Vec<InvoiceListProjection>, i64), InvoiceError> {
        *self.last_filters.lock().expect("lock") = Some(filters.clone());
        let invoices = self.invoices.lock().expect("lock");
        let rows: Vec<InvoiceListProjection> = invoices
            .iter()
            .map(|invoice| InvoiceListProjection {
                id: invoice.id(),
                invoice_number: invoice.invoice_number().to_owned(),
                customer_id: invoice.customer_id(),
                customer_name: invoice.customer_name().to_owned(),
                status: invoice.status().to_owned(),
                payment_type: invoice.payment_type().to_owned(),
                subtotal: invoice.subtotal(),
                returned_total: invoice.returned_total(),
                return_status: invoice.return_status().map(str::to_owned),
                order_id: invoice.order_id(),
                order_number: invoice.order_number().map(str::to_owned),
                created_at: invoice.created_at().to_owned(),
                issue_date: invoice.issue_date().to_owned(),
                due_date: invoice.due_date().to_owned(),
                line_count: invoice.lines().len() as i64,
                paid_amount: 0.0,
                credit_applied: 0.0,
                debit_applied: 0.0,
                overdue: false,
            })
            .collect();
        let total = rows.len() as i64;
        Ok((rows, total))
    }
}
