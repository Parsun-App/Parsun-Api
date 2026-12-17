use crate::features::sales::invoices::invoices::application::dto::response::invoice_list_response::InvoiceListResponse;
use crate::features::sales::invoices::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::invoices::domain::{
    entity::invoice::InvoiceListFilters,
    exceptions::InvoiceError,
    repository::invoice_repository::InvoiceRepository,
};
use crate::shared::dto::PageResponse;

const ALL_STATUSES: [&str; 6] = [
    "DRAFT",
    "PAID",
    "PENDING_PAYMENT",
    "PARTIALLY_PAID",
    "FULLY_RETURNED",
    "CANCELLED",
];

pub struct GetInvoicesUseCase<R: InvoiceRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: InvoiceRepository> GetInvoicesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<uuid::Uuid>,
        statuses: Option<Vec<String>>,
        search: Option<String>,
        return_status: Option<Vec<String>>,
        due_status: Option<String>,
        payment_type: Option<String>,
        product_id: Option<uuid::Uuid>,
        category_id: Option<uuid::Uuid>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
        action: Option<String>,
    ) -> Result<PageResponse<InvoiceListResponse>, InvoiceError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };

        let effective_statuses = if let Some(action) = action {
            let eligible: Vec<&str> = match action.as_str() {
                "EDIT" | "CONFIRM" | "DELETE" => vec!["DRAFT"],
                "CANCEL" => vec!["PENDING_PAYMENT", "PARTIALLY_PAID"],
                "DUPLICATE" => ALL_STATUSES.to_vec(),
                other => {
                    return Err(InvoiceError::Validation(format!(
                        "Unsupported invoice action: {other}"
                    )))
                }
            };
            let selected = match statuses.as_ref() {
                None => eligible,
                Some(list) if list.is_empty() || list.iter().any(|item| item.eq_ignore_ascii_case("ALL")) => {
                    eligible
                }
                Some(list) => eligible
                    .into_iter()
                    .filter(|status| list.iter().any(|item| item.eq_ignore_ascii_case(status)))
                    .collect(),
            };
            if selected.is_empty() {
                return Ok(PageResponse::new(Vec::new(), 0, size, page));
            }
            Some(selected.join(","))
        } else {
            match statuses {
                None => Some("DRAFT,PENDING_PAYMENT,PARTIALLY_PAID".to_owned()),
                Some(list) if list.is_empty() => {
                    Some("DRAFT,PENDING_PAYMENT,PARTIALLY_PAID".to_owned())
                }
                Some(list) if list.iter().any(|item| item.eq_ignore_ascii_case("ALL")) => {
                    Some(ALL_STATUSES.join(","))
                }
                Some(list) => Some(list.join(",")),
            }
        };

        let return_status = return_status.and_then(|list| {
            let filtered: Vec<String> = list
                .into_iter()
                .filter(|value| !value.trim().is_empty())
                .map(|value| value.to_lowercase())
                .collect();
            if filtered.is_empty() {
                None
            } else {
                Some(filtered.join(","))
            }
        });

        let filters = InvoiceListFilters {
            date_from,
            date_to,
            customer_id,
            statuses: effective_statuses,
            search,
            return_status,
            due_status,
            payment_type,
            product_id,
            category_id,
            page,
            size,
            order_by: order_by.unwrap_or_else(|| "createdAt".into()),
            order_dir: order_dir.unwrap_or_else(|| "desc".into()),
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows.iter().map(InvoiceMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
