use crate::features::partners::customers::profile::application::dto::response::customer_list_response::CustomerListResponse;
use crate::features::partners::customers::profile::application::mappers::customer_mapper::CustomerMapper;
use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;
use crate::features::partners::customers::profile::domain::repository::customer_repository::{
    order_fragment, CustomerFilters, CustomerRepository,
};
use crate::shared::dto::PageResponse;

#[derive(Debug, Clone)]
pub struct ListCustomersCommand {
    pub search: Option<String>,
    pub rif: Option<String>,
    pub kind: Option<String>,
    pub active: Option<bool>,
    pub portal_access: Option<bool>,
    pub has_active_warehouse: Option<bool>,
    pub page: i64,
    pub size: i64,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

pub struct ListCustomersUseCase<R: CustomerRepository> {
    repository: R,
}

impl<R: CustomerRepository> ListCustomersUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        command: ListCustomersCommand,
    ) -> Result<PageResponse<CustomerListResponse>, CustomerError> {
        if command.page < 0 || command.size < 1 {
            return Err(CustomerError::Validation(
                "Page must be non-negative and size must be positive".into(),
            ));
        }
        let filters = CustomerFilters {
            search: normalize(command.search),
            rif: normalize(command.rif),
            kind: normalize(command.kind),
            active: Some(command.active.unwrap_or(true)),
            portal_access: command.portal_access,
            has_active_warehouse: command.has_active_warehouse,
        };
        let order = order_fragment(command.order_by.as_deref(), command.order_dir.as_deref());
        if command.action.as_deref() == Some("DELETE") {
            let (customers, _) = self
                .repository
                .list(&filters, 0, i64::MAX, order)
                .await?;
            let ids: Vec<_> = customers.iter().map(|customer| customer.id).collect();
            let with_records = self.repository.ids_with_associated_records(&ids).await?;
            let deletable: Vec<CustomerListResponse> = customers
                .iter()
                .filter(|customer| !with_records.contains(&customer.id))
                .map(|customer| CustomerMapper::to_list(customer, true))
                .collect();
            let total = deletable.len() as i64;
            let from = (command.page * command.size).min(total) as usize;
            let to = (from as i64 + command.size).min(total) as usize;
            let content = deletable[from..to].to_vec();
            return Ok(PageResponse::new(content, total, command.size, command.page));
        }
        let (customers, total) = self
            .repository
            .list(&filters, command.page, command.size, order)
            .await?;
        let ids: Vec<_> = customers.iter().map(|customer| customer.id).collect();
        let with_records = self.repository.ids_with_associated_records(&ids).await?;
        let content = customers
            .iter()
            .map(|customer| {
                CustomerMapper::to_list(customer, !with_records.contains(&customer.id))
            })
            .collect();
        Ok(PageResponse::new(content, total, command.size, command.page))
    }
}

fn normalize(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}
