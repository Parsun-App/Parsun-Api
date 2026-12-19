use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use app::features::partners::customers::profile::application::list::use_case::list_customers_use_case::{
    ListCustomersCommand, ListCustomersUseCase,
};
use app::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use app::features::partners::customers::profile::domain::repository::customer_repository::{
    CustomerFilters, CustomerRepository,
};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Debug, Clone, Default)]
struct ListCall {
    filters: CustomerFilters,
    page: i64,
    size: i64,
    order: String,
}

#[derive(Clone, Default)]
struct FakeCustomers {
    customers: Arc<Mutex<Vec<Customer>>>,
    associated: Arc<Mutex<HashSet<Uuid>>>,
    last_call: Arc<Mutex<Option<ListCall>>>,
}

impl FakeCustomers {
    fn with(customers: Vec<Customer>) -> Self {
        Self {
            customers: Arc::new(Mutex::new(customers)),
            ..Self::default()
        }
    }
    fn mark_associated(&self, id: Uuid) {
        self.associated.lock().expect("lock").insert(id);
    }
    fn last_call(&self) -> ListCall {
        self.last_call.lock().expect("lock").clone().expect("called")
    }
}

impl CustomerRepository for FakeCustomers {
    async fn next_code(&self) -> Result<i64, CustomerError> {
        Ok(1)
    }
    async fn exists_by_rif(&self, _rif: &str) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn exists_by_rif_excluding(&self, _rif: &str, _exclude: Uuid) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn save(&self, customer: &Customer) -> Result<Customer, CustomerError> {
        Ok(customer.clone())
    }
    async fn find_by_id(&self, _id: Uuid) -> Result<Option<Customer>, CustomerError> {
        Ok(None)
    }
    async fn exists_by_id(&self, _id: Uuid) -> Result<bool, CustomerError> {
        Ok(false)
    }
    async fn has_associated_records(&self, id: Uuid) -> Result<bool, CustomerError> {
        Ok(self.associated.lock().expect("lock").contains(&id))
    }
    async fn ids_with_associated_records(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, CustomerError> {
        let associated = self.associated.lock().expect("lock");
        Ok(ids.iter().copied().filter(|id| associated.contains(id)).collect())
    }
    async fn list(
        &self,
        filters: &CustomerFilters,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<Customer>, i64), CustomerError> {
        *self.last_call.lock().expect("lock") = Some(ListCall {
            filters: filters.clone(),
            page,
            size,
            order: order.to_owned(),
        });
        let items = self.customers.lock().expect("lock").clone();
        let filtered: Vec<Customer> = items
            .into_iter()
            .filter(|c| filters.active.is_none_or(|active| c.active == active))
            .filter(|c| filters.kind.as_ref().is_none_or(|kind| c.kind.as_str() == kind))
            .filter(|c| {
                filters.search.as_ref().is_none_or(|term| {
                    c.legal_name.to_lowercase().contains(&term.to_lowercase())
                        || c.rif.to_lowercase().contains(&term.to_lowercase())
                })
            })
            .collect();
        let total = filtered.len() as i64;
        let start = (page.max(0) * size.max(1)) as usize;
        let end = start.saturating_add(size.max(1) as usize).min(filtered.len());
        let rows = if start >= filtered.len() {
            Vec::new()
        } else {
            filtered[start..end].to_vec()
        };
        Ok((rows, total))
    }
    async fn delete(&self, _id: Uuid) -> Result<(), CustomerError> {
        Ok(())
    }
}

fn customer(code: i64, name: &str, rif: &str, active: bool) -> Customer {
    let mut customer =
        Customer::create(code, name, "BUSINESS", rif, "Alias", 0, Decimal::from(0i64)).expect("customer");
    if !active {
        customer.deactivate();
    }
    customer
}

fn command() -> ListCustomersCommand {
    ListCustomersCommand {
        search: None,
        rif: None,
        kind: None,
        active: None,
        portal_access: None,
        has_active_warehouse: None,
        page: 0,
        size: 10,
        order_by: None,
        order_dir: None,
        action: None,
    }
}

#[tokio::test]
async fn validates_pagination() {
    let use_case = ListCustomersUseCase::new(FakeCustomers::default());
    let mut cmd = command();
    cmd.page = -1;
    assert!(matches!(use_case.execute(cmd).await, Err(CustomerError::Validation(_))));
    let mut cmd = command();
    cmd.size = 0;
    assert!(matches!(use_case.execute(cmd).await, Err(CustomerError::Validation(_))));
}

#[tokio::test]
async fn normalizes_filters_without_defaulting_active() {
    let repo = FakeCustomers::with(vec![
        customer(1, "Alpha Corp", "J-11111111-1", true),
        customer(2, "Beta Corp", "J-22222222-2", false),
    ]);
    let use_case = ListCustomersUseCase::new(repo.clone());
    let mut cmd = command();
    cmd.search = Some("  Alpha  ".into());
    cmd.order_by = Some("code".into());
    cmd.order_dir = Some("desc".into());

    let response = use_case.execute(cmd).await.expect("listed");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content[0].legal_name, "Alpha Corp");
    let call = repo.last_call();
    assert_eq!(call.filters.search.as_deref(), Some("Alpha"));
    assert_eq!(call.filters.active, None);
    assert_eq!(call.order, "c.code DESC");
}

#[tokio::test]
async fn applies_explicit_active_filter() {
    let repo = FakeCustomers::with(vec![
        customer(1, "Alpha Corp", "J-11111111-1", true),
        customer(2, "Beta Corp", "J-22222222-2", false),
    ]);
    let use_case = ListCustomersUseCase::new(repo.clone());
    let mut cmd = command();
    cmd.active = Some(true);
    let response = use_case.execute(cmd).await.expect("listed");
    assert_eq!(response.total_elements, 1);
    assert_eq!(repo.last_call().filters.active, Some(true));
}

#[tokio::test]
async fn action_delete_filters_out_customers_with_associated_records() {
    let deletable = customer(1, "Deletable Corp", "J-11111111-1", true);
    let blocked = customer(2, "Blocked Corp", "J-22222222-2", true);
    let blocked_id = blocked.id;
    let repo = FakeCustomers::with(vec![deletable, blocked]);
    repo.mark_associated(blocked_id);
    let use_case = ListCustomersUseCase::new(repo);

    let mut cmd = command();
    cmd.action = Some("DELETE".into());
    cmd.size = 1;
    let response = use_case.execute(cmd).await.expect("listed");
    assert_eq!(response.total_elements, 1);
    assert_eq!(response.content.len(), 1);
    assert_eq!(response.content[0].legal_name, "Deletable Corp");
    assert!(response.content[0].deletable);
}
