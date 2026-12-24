use laravel::numeric::Decimal;
use uuid::Uuid;

use super::invoice_line::InvoiceLine;

#[derive(Debug, Clone)]
pub struct Invoice {
    pub id: Uuid,
    pub invoice_number: String,
    pub customer_id: Uuid,
    pub customer_name: String,
    pub customer_rif: String,
    pub created_by: Option<Uuid>,
    pub created_by_name: Option<String>,
    pub order_id: Option<Uuid>,
    pub order_number: Option<String>,
    pub status: String,
    pub payment_type: Option<String>,
    pub notes: Option<String>,
    pub subtotal: Decimal,
    pub returned_total: Decimal,
    pub return_status: Option<String>,
    pub credit_applied: Decimal,
    pub debit_applied: Decimal,
    pub paid_amount: Decimal,
    pub pending_approval_amount: Decimal,
    pub cancelled_at: Option<String>,
    pub cancelled_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    pub lines: Vec<InvoiceLine>,
}

impl Invoice {
    pub fn total(&self) -> Decimal {
        let total = self.subtotal.clone() - self.returned_total.clone() - self.credit_applied.clone()
            + self.debit_applied.clone();
        if total < Decimal::from(0) {
            Decimal::from(0)
        } else {
            total
        }
    }

    pub fn balance(&self) -> Decimal {
        self.total() - self.paid_amount.clone()
    }

    pub fn status_label(&self) -> &'static str {
        match self.status.as_str() {
            "DRAFT" => "Borrador",
            "PAID" => "Pagada",
            "PENDING_PAYMENT" => "Pendiente de Pago",
            "PARTIALLY_PAID" => "Parcialmente Pagada",
            "FULLY_RETURNED" => "Totalmente Devuelta",
            "CANCELLED" => "Cancelada",
            _ => "",
        }
    }
}
