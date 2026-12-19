use uuid::Uuid;

use crate::features::portal::application::domain::repository::*;
use crate::features::portal::application::dto::response::{PortalDashboardResponse, RecentActivityItem};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::application::mappers::money;

pub struct GetPortalDashboardUseCase<R: PortalRepository> {
    repository: R,
}

impl<R: PortalRepository> GetPortalDashboardUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, customer_id: Uuid) -> Result<PortalDashboardResponse, PortalError> {
        let quotes = self.repository.list_all_quotes_for_customer(customer_id).await?;
        let orders = self.repository.list_all_orders_for_customer(customer_id).await?;
        let pending_statuses = vec!["PENDING_PAYMENT".to_owned(), "PARTIALLY_PAID".to_owned()];
        let pending_invoices = self
            .repository
            .list_invoices_for_dashboard(customer_id, &pending_statuses)
            .await?;

        let draft_quotes = quotes
            .iter()
            .filter(|quote| quote.status == "DRAFT" || quote.status == "CUSTOMER_DRAFT")
            .count() as i64;
        let confirmed_orders = orders.iter().filter(|order| order.status == "CONFIRMED").count() as i64;
        let pending_orders = orders
            .iter()
            .filter(|order| order.status == "DRAFT" || order.status == "CUSTOMER_DRAFT")
            .count() as i64;
        let pending_invoices_count = pending_invoices.len() as i64;
        let pending_amount: DecimalTotal = pending_invoices.iter().map(|invoice| money(&invoice.balance())).sum();
        let _ = pending_amount;

        let mut recent: Vec<RecentActivityItem> = Vec::new();
        for quote in &quotes {
            recent.push(RecentActivityItem {
                kind: "QUOTE".into(),
                id: quote.id.to_string(),
                number: quote.quote_number.clone(),
                status: quote.status.clone(),
                amount: money(&quote.subtotal),
                date: Some(quote.created_at.clone()),
            });
        }
        for order in &orders {
            recent.push(RecentActivityItem {
                kind: "ORDER".into(),
                id: order.id.to_string(),
                number: order.order_number.clone(),
                status: order.status.clone(),
                amount: money(&order.subtotal),
                date: Some(order.created_at.clone()),
            });
        }
        for invoice in &pending_invoices {
            recent.push(RecentActivityItem {
                kind: "INVOICE".into(),
                id: invoice.id.to_string(),
                number: invoice.invoice_number.clone(),
                status: invoice.status.clone(),
                amount: money(&invoice.subtotal),
                date: Some(invoice.created_at.clone()),
            });
        }
        recent.sort_by(|left, right| right.date.cmp(&left.date));
        recent.truncate(10);

        let pending_amount: f64 = pending_invoices.iter().map(|invoice| money(&invoice.balance())).sum();
        let available_balance = money(&self.repository.customer_balance(customer_id).await?);

        Ok(PortalDashboardResponse {
            draft_quotes,
            confirmed_orders,
            pending_invoices: pending_invoices_count,
            pending_amount,
            available_balance,
            recent_activity: recent,
            pending_orders,
        })
    }
}

type DecimalTotal = f64;
