use crate::features::sales::quotes::application::dto::response::quote_list_response::QuoteListResponse;
use crate::features::sales::quotes::application::mappers::quote_mapper::QuoteMapper;
use crate::features::sales::quotes::domain::{
    entity::quote::QuoteListFilters, exceptions::QuoteError, repository::quote_repository::QuoteRepository,
};
use crate::shared::dto::PageResponse;

fn parse_status_filter(status: Option<&str>) -> (bool, Vec<String>) {
    let mut all_statuses = false;
    let mut statuses = Vec::new();
    for value in status.unwrap_or_default().split(',') {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.eq_ignore_ascii_case("ALL") {
            all_statuses = true;
            continue;
        }
        if trimmed.eq_ignore_ascii_case("DRAFTS") {
            for draft in ["DRAFT", "CUSTOMER_DRAFT"] {
                if !statuses.iter().any(|item: &String| item == draft) {
                    statuses.push(draft.to_owned());
                }
            }
            continue;
        }
        let normalized = trimmed.to_ascii_uppercase();
        if !statuses.iter().any(|item| item == &normalized) {
            statuses.push(normalized);
        }
    }
    (all_statuses, statuses)
}

pub struct GetQuotesUseCase<R: QuoteRepository> {
    repository: R,
}

#[allow(clippy::too_many_arguments)]
impl<R: QuoteRepository> GetQuotesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_page(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        customer_id: Option<uuid::Uuid>,
        status: Option<String>,
        product_id: Option<uuid::Uuid>,
        category_id: Option<uuid::Uuid>,
        search: Option<String>,
        page: i64,
        size: i64,
        order_by: Option<String>,
        order_dir: Option<String>,
        action: Option<String>,
    ) -> Result<PageResponse<QuoteListResponse>, QuoteError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(200) };
        let mut eligible_for_deletion_only = false;
        let mut require_stock_assigned_customer_draft = false;
        let (all_statuses, requested_statuses) = parse_status_filter(status.as_deref());
        let effective_status = match action.as_deref() {
            None => {
                if all_statuses {
                    Some("ALL".to_owned())
                } else if requested_statuses.is_empty() {
                    None
                } else {
                    Some(requested_statuses.join(","))
                }
            }
            Some(action) => {
                let eligible: Vec<&str> = match action {
                    "EDIT" | "CANCEL" | "DELETE" => vec!["DRAFT", "CUSTOMER_DRAFT"],
                    "CONVERT_TO_ORDER" | "CONVERT_TO_INVOICE" => {
                        require_stock_assigned_customer_draft = true;
                        vec!["DRAFT", "CUSTOMER_DRAFT"]
                    }
                    "ASSIGN_STOCK" => vec!["CUSTOMER_DRAFT"],
                    other => return Err(QuoteError::Validation(format!("Unsupported quote action: {other}"))),
                };
                if action == "DELETE" {
                    eligible_for_deletion_only = true;
                }
                let selected: Vec<&str> = if all_statuses || requested_statuses.is_empty() {
                    eligible
                } else {
                    eligible
                        .into_iter()
                        .filter(|status| {
                            requested_statuses
                                .iter()
                                .any(|requested| requested.eq_ignore_ascii_case(status))
                        })
                        .collect()
                };
                if selected.is_empty() {
                    return Ok(PageResponse::new(Vec::new(), 0, size, page));
                }
                if selected.len() == 2 && selected.contains(&"DRAFT") && selected.contains(&"CUSTOMER_DRAFT") {
                    Some("DRAFTS".to_owned())
                } else {
                    Some(selected.join(","))
                }
            }
        };
        let filters = QuoteListFilters {
            date_from,
            date_to,
            customer_id,
            status: effective_status,
            product_id,
            category_id,
            search,
            page,
            size,
            order_by: order_by.unwrap_or_else(|| "createdAt".into()),
            order_dir: order_dir.unwrap_or_else(|| "desc".into()),
            eligible_for_deletion_only,
            require_stock_assigned_customer_draft,
        };
        let (rows, total) = self.repository.find_page(&filters).await?;
        let content = rows.iter().map(QuoteMapper::to_list_response).collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
