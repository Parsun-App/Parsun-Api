use std::cell::RefCell;
use std::rc::Rc;

use app::features::portal::application::domain::entity::{
    Address, Customer, CustomerCreditStatus, CustomerProfile, Invoice, InvoiceBalance, Notification, Order,
    OrderProductInfo, Payment, PaymentMethod, PaymentSplit, PaymentTarget, Product, Quote, RefreshToken,
};
use app::features::portal::application::domain::repository::{
    CustomerRepository, InvoiceRepository, NotificationRepository, OrderRepository, PaymentRepository,
    ProductRepository, QuoteRepository, RefreshTokenRepository,
};
use app::features::portal::application::exceptions::portal_exception::PortalError;
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Default, Clone)]
pub struct FakeState {
    pub customers: Vec<Customer>,
    pub profiles: Vec<CustomerProfile>,
    pub refresh_tokens: Vec<(String, RefreshToken)>,
    pub invoices: Vec<Invoice>,
    pub orders: Vec<Order>,
    pub quotes: Vec<Quote>,
    pub payments: Vec<Payment>,
    pub payment_targets: Vec<PaymentTarget>,
    pub payment_splits: Vec<PaymentSplit>,
    pub products: Vec<Product>,
    pub order_products: Vec<OrderProductInfo>,
    pub accessible_products: Vec<(Uuid, Uuid)>,
    pub payment_methods: Vec<PaymentMethod>,
    pub balances: Vec<(Uuid, InvoiceBalance)>,
    pub notifications: Vec<(Uuid, Notification)>,
    pub password_updates: Vec<(Uuid, String)>,
    pub credit: (Decimal, Decimal),
    pub customer_balance: Decimal,
}

#[derive(Clone)]
pub struct FakePortalRepository {
    pub state: Rc<RefCell<FakeState>>,
}

impl Default for FakePortalRepository {
    fn default() -> Self {
        Self {
            state: Rc::new(RefCell::new(FakeState::default())),
        }
    }
}

impl FakePortalRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl CustomerRepository for FakePortalRepository {
    async fn find_customer_auth_by_rif(&self, rif: &str) -> Result<Option<Customer>, PortalError> {
        Ok(self.state.borrow().customers.iter().find(|c| c.rif == rif).cloned())
    }
    async fn find_customer_auth_by_id(&self, id: Uuid) -> Result<Option<Customer>, PortalError> {
        Ok(self.state.borrow().customers.iter().find(|c| c.id == id).cloned())
    }
    async fn update_customer_password(&self, id: Uuid, hashed: &str) -> Result<(), PortalError> {
        self.state.borrow_mut().password_updates.push((id, hashed.to_owned()));
        Ok(())
    }
    async fn find_customer_profile(&self, id: Uuid) -> Result<Option<CustomerProfile>, PortalError> {
        Ok(self.state.borrow().profiles.iter().find(|p| p.id == id).cloned())
    }
    async fn customer_name(&self, customer_id: Uuid) -> Result<String, PortalError> {
        Ok(self
            .state
            .borrow()
            .customers
            .iter()
            .find(|c| c.id == customer_id)
            .map(|c| c.legal_name.clone())
            .unwrap_or_else(|| "Cliente".into()))
    }
    async fn customer_credit(&self, _customer_id: Uuid) -> Result<(Decimal, Decimal), PortalError> {
        Ok(self.state.borrow().credit.clone())
    }
    async fn customer_balance(&self, _customer_id: Uuid) -> Result<Decimal, PortalError> {
        Ok(self.state.borrow().customer_balance.clone())
    }
    async fn customer_credit_status(&self, _customer_id: Uuid) -> Result<CustomerCreditStatus, PortalError> {
        let credit = self.state.borrow().credit.clone();
        Ok(CustomerCreditStatus {
            credit_limit: credit.0.clone(),
            balance_in_favor: self.state.borrow().customer_balance.clone(),
            current_debt: Decimal::from(0),
            pending_orders_amount: Decimal::from(0),
            available_credit: credit.1,
        })
    }
    async fn order_paid_amount(&self, order_id: Uuid) -> Result<Decimal, PortalError> {
        Ok(self
            .state
            .borrow()
            .payments
            .iter()
            .filter(|payment| payment.target_order_id == Some(order_id) && payment.status != "REJECTED")
            .map(|payment| payment.amount.clone())
            .fold(Decimal::from(0), |acc, value| acc + value))
    }
}

impl RefreshTokenRepository for FakePortalRepository {
    async fn save_refresh_token(&self, subject_id: Uuid, token: &str, _expires_secs: i32) -> Result<(), PortalError> {
        self.state.borrow_mut().refresh_tokens.push((
            token.to_owned(),
            RefreshToken {
                subject_id,
                subject_type: "CUSTOMER".into(),
                valid: true,
            },
        ));
        Ok(())
    }
    async fn find_refresh_token(&self, token: &str) -> Result<Option<RefreshToken>, PortalError> {
        Ok(self
            .state
            .borrow()
            .refresh_tokens
            .iter()
            .find(|(raw, _)| raw == token)
            .map(|(_, value)| value.clone()))
    }
    async fn revoke_refresh_token(&self, token: &str) -> Result<bool, PortalError> {
        let mut state = self.state.borrow_mut();
        let mut found = false;
        for (raw, value) in state.refresh_tokens.iter_mut() {
            if raw == token {
                value.valid = false;
                found = true;
            }
        }
        Ok(found)
    }
}

impl InvoiceRepository for FakePortalRepository {
    #[allow(clippy::too_many_arguments)]
    async fn list_invoices(
        &self,
        customer_id: Uuid,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        statuses: &[String],
        _return_status: Option<&[String]>,
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        search: Option<&str>,
        _order_by: Option<&str>,
        _order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Invoice>, i64), PortalError> {
        let state = self.state.borrow();
        let filtered: Vec<Invoice> = state
            .invoices
            .iter()
            .filter(|invoice| {
                invoice.customer_id == customer_id
                    && (statuses.is_empty() || statuses.contains(&invoice.status))
                    && search.is_none_or(|s| invoice.invoice_number.contains(s))
            })
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size).max(0) as usize;
        let content = filtered.into_iter().skip(start).take(size.max(0) as usize).collect();
        Ok((content, total))
    }
    async fn list_invoices_for_dashboard(
        &self,
        customer_id: Uuid,
        statuses: &[String],
    ) -> Result<Vec<Invoice>, PortalError> {
        Ok(self
            .state
            .borrow()
            .invoices
            .iter()
            .filter(|invoice| invoice.customer_id == customer_id && statuses.contains(&invoice.status))
            .cloned()
            .collect())
    }
    async fn find_invoice_by_id(&self, id: Uuid) -> Result<Option<Invoice>, PortalError> {
        Ok(self
            .state
            .borrow()
            .invoices
            .iter()
            .find(|invoice| invoice.id == id)
            .cloned())
    }
}

impl OrderRepository for FakePortalRepository {
    #[allow(clippy::too_many_arguments)]
    async fn list_orders(
        &self,
        customer_id: Uuid,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        status: Option<&str>,
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        _search: Option<&str>,
        _order_by: Option<&str>,
        _order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Order>, i64), PortalError> {
        let state = self.state.borrow();
        let filtered: Vec<Order> = state
            .orders
            .iter()
            .filter(|order| {
                order.customer_id == customer_id
                    && status.is_none_or(|s| {
                        s.split(',').any(|value| value.trim() == order.status)
                    })
            })
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size).max(0) as usize;
        Ok((
            filtered.into_iter().skip(start).take(size.max(0) as usize).collect(),
            total,
        ))
    }
    async fn list_all_orders_for_customer(&self, customer_id: Uuid) -> Result<Vec<Order>, PortalError> {
        Ok(self
            .state
            .borrow()
            .orders
            .iter()
            .filter(|o| o.customer_id == customer_id)
            .cloned()
            .collect())
    }
    async fn find_order_by_id(&self, id: Uuid) -> Result<Option<Order>, PortalError> {
        Ok(self.state.borrow().orders.iter().find(|o| o.id == id).cloned())
    }
    async fn next_order_number(&self, _year: i32) -> Result<i32, PortalError> {
        Ok(self.state.borrow().orders.len() as i32 + 1)
    }
    async fn insert_order(&self, order: &Order) -> Result<(), PortalError> {
        self.state.borrow_mut().orders.push(order.clone());
        Ok(())
    }
    async fn replace_order_lines(&self, order: &Order) -> Result<(), PortalError> {
        if let Some(existing) = self.state.borrow_mut().orders.iter_mut().find(|o| o.id == order.id) {
            existing.lines = order.lines.clone();
            existing.subtotal = order.subtotal.clone();
        }
        Ok(())
    }
    async fn update_order_header(&self, order: &Order) -> Result<(), PortalError> {
        if let Some(existing) = self.state.borrow_mut().orders.iter_mut().find(|o| o.id == order.id) {
            existing.notes = order.notes.clone();
            existing.subtotal = order.subtotal.clone();
            existing.line_count = order.line_count;
        }
        Ok(())
    }
    async fn cancel_order(&self, id: Uuid, reason: &str) -> Result<(), PortalError> {
        if let Some(order) = self.state.borrow_mut().orders.iter_mut().find(|o| o.id == id) {
            order.status = "CANCELLED".into();
            order.cancelled_reason = Some(reason.to_owned());
        }
        Ok(())
    }
    async fn confirm_order(&self, id: Uuid) -> Result<(), PortalError> {
        if let Some(order) = self.state.borrow_mut().orders.iter_mut().find(|o| o.id == id) {
            order.status = "CONFIRMED".into();
        }
        Ok(())
    }
}

impl QuoteRepository for FakePortalRepository {
    #[allow(clippy::too_many_arguments)]
    async fn list_quotes(
        &self,
        customer_id: Uuid,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        status: Option<&str>,
        _product_id: Option<Uuid>,
        _category_id: Option<Uuid>,
        _search: Option<&str>,
        _order_by: Option<&str>,
        _order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Quote>, i64), PortalError> {
        let state = self.state.borrow();
        let filtered: Vec<Quote> = state
            .quotes
            .iter()
            .filter(|quote| {
                quote.customer_id == customer_id
                    && status.is_none_or(|s| {
                        s.split(',').any(|value| value.trim() == quote.status)
                    })
            })
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size).max(0) as usize;
        Ok((
            filtered.into_iter().skip(start).take(size.max(0) as usize).collect(),
            total,
        ))
    }
    async fn list_all_quotes_for_customer(&self, customer_id: Uuid) -> Result<Vec<Quote>, PortalError> {
        Ok(self
            .state
            .borrow()
            .quotes
            .iter()
            .filter(|q| q.customer_id == customer_id)
            .cloned()
            .collect())
    }
    async fn find_quote_by_id(&self, id: Uuid) -> Result<Option<Quote>, PortalError> {
        Ok(self.state.borrow().quotes.iter().find(|q| q.id == id).cloned())
    }
    async fn next_quote_number(&self, _year: i32) -> Result<i32, PortalError> {
        Ok(self.state.borrow().quotes.len() as i32 + 1)
    }
    async fn insert_quote(&self, quote: &Quote) -> Result<(), PortalError> {
        self.state.borrow_mut().quotes.push(quote.clone());
        Ok(())
    }
    async fn replace_quote_lines(&self, quote: &Quote) -> Result<(), PortalError> {
        if let Some(existing) = self.state.borrow_mut().quotes.iter_mut().find(|q| q.id == quote.id) {
            existing.lines = quote.lines.clone();
            existing.subtotal = quote.subtotal.clone();
        }
        Ok(())
    }
    async fn update_quote_header(&self, quote: &Quote) -> Result<(), PortalError> {
        if let Some(existing) = self.state.borrow_mut().quotes.iter_mut().find(|q| q.id == quote.id) {
            existing.notes = quote.notes.clone();
            existing.expiry_date = quote.expiry_date.clone();
            existing.subtotal = quote.subtotal.clone();
        }
        Ok(())
    }
    async fn cancel_quote(&self, id: Uuid, reason: &str) -> Result<(), PortalError> {
        if let Some(quote) = self.state.borrow_mut().quotes.iter_mut().find(|q| q.id == id) {
            quote.status = "CANCELLED".into();
            quote.cancelled_reason = Some(reason.to_owned());
        }
        Ok(())
    }
    async fn mark_quote_converted(&self, id: Uuid, order_id: Uuid, order_number: &str) -> Result<(), PortalError> {
        if let Some(quote) = self.state.borrow_mut().quotes.iter_mut().find(|q| q.id == id) {
            quote.order_id = Some(order_id);
            quote.order_number = Some(order_number.to_owned());
            quote.status = "CONVERTED".into();
        }
        Ok(())
    }
}

impl PaymentRepository for FakePortalRepository {
    #[allow(clippy::too_many_arguments)]
    async fn list_payments(
        &self,
        customer_id: Uuid,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _payment_type: Option<&str>,
        status: Option<&str>,
        search: Option<&str>,
        _order_by: Option<&str>,
        _order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Payment>, i64), PortalError> {
        let state = self.state.borrow();
        let filtered: Vec<Payment> = state
            .payments
            .iter()
            .filter(|payment| {
                payment.customer_id == customer_id
                    && status.is_none_or(|s| {
                        s.split(',').any(|value| value.trim() == payment.status)
                    })
                    && search.is_none_or(|s| payment.payment_number.contains(s))
            })
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size).max(0) as usize;
        Ok((
            filtered.into_iter().skip(start).take(size.max(0) as usize).collect(),
            total,
        ))
    }
    async fn list_all_payments(
        &self,
        customer_id: Uuid,
        _date_from: Option<&str>,
        _date_to: Option<&str>,
        _payment_type: Option<&str>,
        status: Option<&str>,
    ) -> Result<Vec<Payment>, PortalError> {
        Ok(self
            .state
            .borrow()
            .payments
            .iter()
            .filter(|p| {
                p.customer_id == customer_id
                    && status.is_none_or(|s| s.split(',').any(|value| value.trim() == p.status))
            })
            .cloned()
            .collect())
    }
    async fn find_payment_by_id(&self, id: Uuid) -> Result<Option<Payment>, PortalError> {
        Ok(self.state.borrow().payments.iter().find(|p| p.id == id).cloned())
    }
    async fn next_payment_number(&self, _year: i32, _payment_date: &str) -> Result<i32, PortalError> {
        Ok(self.state.borrow().payments.len() as i32 + 1)
    }
    async fn insert_payment(&self, payment: &Payment) -> Result<Payment, PortalError> {
        self.state.borrow_mut().payments.push(payment.clone());
        Ok(payment.clone())
    }
    async fn insert_payment_splits(&self, splits: &[PaymentSplit]) -> Result<(), PortalError> {
        self.state.borrow_mut().payment_splits.extend_from_slice(splits);
        Ok(())
    }
    async fn find_payment_splits(&self, payment_id: Uuid) -> Result<Vec<PaymentSplit>, PortalError> {
        Ok(self
            .state
            .borrow()
            .payment_splits
            .iter()
            .filter(|split| split.payment_id == payment_id)
            .cloned()
            .collect())
    }
    async fn insert_payment_targets(&self, targets: &[PaymentTarget]) -> Result<(), PortalError> {
        self.state.borrow_mut().payment_targets.extend(targets.iter().cloned());
        Ok(())
    }
    async fn list_pending_payments(
        &self,
        customer_id: Uuid,
        invoice_id: Option<Uuid>,
    ) -> Result<Vec<Payment>, PortalError> {
        Ok(self
            .state
            .borrow()
            .payments
            .iter()
            .filter(|p| {
                p.customer_id == customer_id
                    && p.status == "PENDING"
                    && invoice_id.is_none_or(|id| p.target_invoice_id == Some(id))
            })
            .cloned()
            .collect())
    }
    async fn unpaid_invoice_balances(&self, customer_id: Uuid) -> Result<Vec<InvoiceBalance>, PortalError> {
        Ok(self
            .state
            .borrow()
            .balances
            .iter()
            .filter(|(id, _)| *id == customer_id || *id == Uuid::nil())
            .map(|(_, balance)| balance.clone())
            .collect())
    }
    async fn list_payment_methods(&self) -> Result<Vec<PaymentMethod>, PortalError> {
        Ok(self
            .state
            .borrow()
            .payment_methods
            .iter()
            .filter(|m| m.active)
            .cloned()
            .collect())
    }
    async fn consume_customer_balance(
        &self,
        _customer_id: Uuid,
        amount: Decimal,
        _invoice_id: Option<Uuid>,
        _invoice_number: Option<String>,
    ) -> Result<(), PortalError> {
        let mut state = self.state.borrow_mut();
        if amount > state.customer_balance {
            return Err(PortalError::Validation("Amount exceeds current balance".into()));
        }
        state.customer_balance = state.customer_balance.clone() - amount;
        Ok(())
    }
    async fn allocate_payment(
        &self,
        _payment_id: Uuid,
        _invoice_id: Uuid,
        _amount: Decimal,
    ) -> Result<(), PortalError> {
        Ok(())
    }
    async fn recalculate_invoice_status(&self, _invoice_id: Uuid) -> Result<(), PortalError> {
        Ok(())
    }
}

impl ProductRepository for FakePortalRepository {
    async fn product_accessible(&self, customer_id: Uuid, product_id: Uuid) -> Result<bool, PortalError> {
        Ok(self
            .state
            .borrow()
            .accessible_products
            .contains(&(customer_id, product_id)))
    }
    async fn list_products(
        &self,
        _customer_id: Uuid,
        search: Option<&str>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Product>, i64), PortalError> {
        let state = self.state.borrow();
        let filtered: Vec<Product> = state
            .products
            .iter()
            .filter(|p| {
                search.is_none_or(|s| p.name.contains(s) || p.code.contains(s))
                    && category_id.is_none_or(|id| p.category_id == Some(id))
            })
            .cloned()
            .collect();
        let total = filtered.len() as i64;
        let start = (page * size).max(0) as usize;
        Ok((
            filtered.into_iter().skip(start).take(size.max(0) as usize).collect(),
            total,
        ))
    }
    async fn find_product_for_order(&self, product_id: Uuid) -> Result<Option<OrderProductInfo>, PortalError> {
        Ok(self
            .state
            .borrow()
            .order_products
            .iter()
            .find(|p| p.id == product_id)
            .cloned())
    }
    async fn list_catalog_products(
        &self,
        _customer_id: Uuid,
        _category_ids: Option<&[Uuid]>,
    ) -> Result<Vec<Product>, PortalError> {
        Ok(self
            .state
            .borrow()
            .products
            .iter()
            .filter(|p| p.active)
            .cloned()
            .collect())
    }
}

impl NotificationRepository for FakePortalRepository {
    async fn list_notifications(
        &self,
        customer_id: Uuid,
        unread: Option<bool>,
    ) -> Result<Vec<Notification>, PortalError> {
        Ok(self
            .state
            .borrow()
            .notifications
            .iter()
            .filter(|(id, n)| *id == customer_id && unread.is_none_or(|u| n.is_read != u))
            .map(|(_, n)| n.clone())
            .collect())
    }
    async fn count_unread_notifications(&self, customer_id: Uuid) -> Result<i64, PortalError> {
        Ok(self
            .state
            .borrow()
            .notifications
            .iter()
            .filter(|(id, n)| *id == customer_id && !n.is_read)
            .count() as i64)
    }
    async fn mark_notification_read(&self, id: Uuid, customer_id: Uuid) -> Result<Option<Notification>, PortalError> {
        let mut state = self.state.borrow_mut();
        if let Some((_, notification)) = state
            .notifications
            .iter_mut()
            .find(|(customer, n)| *customer == customer_id && n.id == id)
        {
            notification.is_read = true;
            notification.read_at = Some("2026-12-16T10:00:00".into());
            return Ok(Some(notification.clone()));
        }
        Ok(None)
    }
    async fn mark_all_notifications_read(&self, customer_id: Uuid) -> Result<(), PortalError> {
        for (customer, notification) in self.state.borrow_mut().notifications.iter_mut() {
            if *customer == customer_id {
                notification.is_read = true;
            }
        }
        Ok(())
    }
}

pub fn sample_customer(id: Uuid, rif: &str, portal_password: Option<String>) -> Customer {
    Customer {
        id,
        legal_name: "Cliente Prueba".into(),
        rif: rif.into(),
        alias: Some("Cliente".into()),
        email: Some("cliente@test.local".into()),
        portal_password,
        active: true,
        portal_access: true,
        price_type_id: None,
        payment_type: Some("CREDIT".into()),
        created_at: "2026-01-01T00:00:00".into(),
        updated_at: "2026-01-01T00:00:00".into(),
    }
}

pub fn sample_invoice(id: Uuid, customer_id: Uuid, status: &str, subtotal: Decimal, paid: Decimal) -> Invoice {
    Invoice {
        id,
        invoice_number: format!("INV-2026-{}", &id.simple().to_string()[..5]),
        customer_id,
        customer_name: "Cliente Prueba".into(),
        customer_rif: "J-12345678-9".into(),
        created_by: None,
        created_by_name: None,
        order_id: None,
        order_number: None,
        status: status.into(),
        payment_type: Some("CREDIT".into()),
        notes: None,
        subtotal,
        returned_total: Decimal::from(0),
        return_status: None,
        credit_applied: Decimal::from(0),
        debit_applied: Decimal::from(0),
        paid_amount: paid,
        pending_approval_amount: Decimal::from(0),
        cancelled_at: None,
        cancelled_reason: None,
        created_at: "2026-12-16T10:00:00".into(),
        updated_at: "2026-12-16T10:00:00".into(),
        issue_date: Some("2026-12-16".into()),
        due_date: Some("2027-01-15".into()),
        lines: Vec::new(),
    }
}

pub fn sample_order(id: Uuid, customer_id: Uuid, status: &str) -> Order {
    Order {
        id,
        order_number: "ORD-2026-00001".into(),
        customer_id,
        customer_name: "Cliente Prueba".into(),
        customer_rif: "J-12345678-9".into(),
        created_by: None,
        created_by_name: None,
        status: status.into(),
        notes: None,
        subtotal: Decimal::from(100),
        invoice_id: None,
        invoice_number: None,
        cancelled_at: None,
        cancelled_reason: None,
        created_at: "2026-12-16T10:00:00".into(),
        updated_at: "2026-12-16T10:00:00".into(),
        stock_assigned: false,
        line_count: 0,
        lines: Vec::new(),
    }
}

pub fn sample_quote(id: Uuid, customer_id: Uuid, status: &str) -> Quote {
    Quote {
        id,
        quote_number: "PRE-2026-0001".into(),
        customer_id,
        customer_name: "Cliente Prueba".into(),
        customer_rif: "J-12345678-9".into(),
        created_by: None,
        created_by_name: None,
        status: status.into(),
        expiry_date: None,
        notes: None,
        subtotal: Decimal::from(100),
        order_id: None,
        order_number: None,
        invoice_id: None,
        invoice_number: None,
        cancelled_at: None,
        cancelled_reason: None,
        created_at: "2026-12-16T10:00:00".into(),
        updated_at: "2026-12-16T10:00:00".into(),
        stock_assigned: false,
        lines: Vec::new(),
    }
}

pub fn sample_payment(id: Uuid, customer_id: Uuid, status: &str, amount: Decimal) -> Payment {
    Payment {
        id,
        payment_number: "PAY-2026-0001".into(),
        customer_id,
        amount,
        balance_amount: Decimal::from(0),
        payment_method_id: None,
        payment_method_name: None,
        source: "PAYMENT_METHOD".into(),
        reference_number: Some("REF".into()),
        payment_date: "2026-12-16".into(),
        notes: None,
        status: status.into(),
        applied_amount: Decimal::from(0),
        created_by: None,
        created_by_name: None,
        created_at: "2026-12-16T10:00:00".into(),
        updated_at: "2026-12-16T10:00:00".into(),
        cancelled_reason: None,
        verified_by: None,
        verified_by_name: None,
        verified_at: None,
        target_invoice_id: None,
        target_order_id: None,
        is_advance: false,
        voucher_path: None,
    }
}

pub fn sample_address(customer_id: Uuid) -> Address {
    Address {
        id: Uuid::new_v4(),
        customer_id,
        address: "Av. Test 1".into(),
        billing: true,
        active: true,
    }
}
