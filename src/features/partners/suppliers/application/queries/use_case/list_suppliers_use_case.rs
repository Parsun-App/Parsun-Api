use crate::features::partners::suppliers::application::dto::response::supplier_list_response::SupplierListResponse;
use crate::features::partners::suppliers::application::mappers::supplier_mapper::SupplierMapper;
use crate::features::partners::suppliers::domain::entity::supplier::SupplierError;
use crate::features::partners::suppliers::domain::repository::supplier_repository::{
    order_fragment, SupplierFilters, SupplierRepository,
};
use crate::shared::dto::PageResponse;

#[derive(Debug, Clone)]
pub struct ListSuppliersCommand {
    pub search: Option<String>,
    pub kind: Option<String>,
    pub active: Option<bool>,
    pub page: i64,
    pub size: i64,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

pub struct ListSuppliersUseCase<R: SupplierRepository> {
    repository: R,
}

impl<R: SupplierRepository> ListSuppliersUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        command: ListSuppliersCommand,
    ) -> Result<PageResponse<SupplierListResponse>, SupplierError> {
        if command.page < 0 || command.size < 1 {
            return Err(SupplierError::Validation(
                "Page must be non-negative and size must be positive".into(),
            ));
        }
        let filters = SupplierFilters {
            search: normalize(command.search),
            kind: normalize(command.kind),
            active: command.active,
        };
        let order = order_fragment(command.order_by.as_deref(), command.order_dir.as_deref());
        if command.action.as_deref() == Some("DELETE") {
            let (suppliers, _) = self
                .repository
                .list(&filters, 0, i64::MAX, order)
                .await?;
            let ids: Vec<_> = suppliers.iter().map(|supplier| supplier.id).collect();
            let with_purchases = self.repository.ids_with_purchases(&ids).await?;
            let deletable: Vec<SupplierListResponse> = suppliers
                .iter()
                .filter(|supplier| !with_purchases.contains(&supplier.id))
                .map(|supplier| SupplierMapper::to_list(supplier, false))
                .collect();
            let total = deletable.len() as i64;
            let from = (command.page * command.size).min(total) as usize;
            let to = (from as i64 + command.size).min(total) as usize;
            let content = deletable[from..to].to_vec();
            return Ok(PageResponse::new(content, total, command.size, command.page));
        }
        let (suppliers, total) = self
            .repository
            .list(&filters, command.page, command.size, order)
            .await?;
        let ids: Vec<_> = suppliers.iter().map(|supplier| supplier.id).collect();
        let with_purchases = self.repository.ids_with_purchases(&ids).await?;
        let content = suppliers
            .iter()
            .map(|supplier| {
                SupplierMapper::to_list(supplier, with_purchases.contains(&supplier.id))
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
