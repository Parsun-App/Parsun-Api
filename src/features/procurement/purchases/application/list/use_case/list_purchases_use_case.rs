use uuid::Uuid;

use crate::features::procurement::purchases::application::dto::response::purchase_list_response::PurchaseListResponse;
use crate::features::procurement::purchases::application::mappers::purchase_mapper::PurchaseMapper;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::shared::dto::PageResponse;

const DRAFT_STATUSES: [&str; 1] = ["DRAFT"];
const ALL_STATUSES: [&str; 11] = [
    "DRAFT",
    "MANUFACTURING",
    "SENT",
    "RECEIVING",
    "CONFIRMED",
    "PAID",
    "PARTIALLY_PAID",
    "OVERDUE",
    "CANCELLED",
    "PARTIAL_RETURN",
    "FULLY_RETURNED",
];
const CANCELLABLE_STATUSES: [&str; 6] = [
    "DRAFT",
    "MANUFACTURING",
    "SENT",
    "RECEIVING",
    "CONFIRMED",
    "PARTIALLY_PAID",
];

pub fn default_statuses() -> Vec<String> {
    ALL_STATUSES
        .iter()
        .filter(|status| **status != "CONFIRMED")
        .map(|status| (*status).to_owned())
        .collect()
}

pub fn normalize_statuses(status: Option<&str>) -> Vec<String> {
    let Some(status) = status else {
        return default_statuses();
    };
    if status.trim().is_empty() {
        return default_statuses();
    }
    let mut requested: Vec<String> = Vec::new();
    for value in status.split(',') {
        let trimmed = value.trim();
        if !trimmed.is_empty() && !requested.iter().any(|v| v == trimmed) {
            requested.push(trimmed.to_owned());
        }
    }
    if requested.iter().any(|v| v == "ALL") {
        return ALL_STATUSES.iter().map(|v| (*v).to_owned()).collect();
    }
    let valid: Vec<String> = requested
        .into_iter()
        .filter(|value| ALL_STATUSES.contains(&value.as_str()))
        .collect();
    if valid.is_empty() {
        default_statuses()
    } else {
        valid
    }
}

pub struct ListPurchasesUseCase<R> {
    purchase_repository: R,
}

impl<R: PurchaseRepository> ListPurchasesUseCase<R> {
    pub fn new(purchase_repository: R) -> Self {
        Self { purchase_repository }
    }

    pub async fn execute_list(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        supplier_id: Option<Uuid>,
        status: Option<String>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        order_by: String,
        order_dir: String,
    ) -> Result<Vec<PurchaseListResponse>, PurchaseError> {
        let statuses = normalize_statuses(status.as_deref());
        let rows = self
            .purchase_repository
            .find_all_with_filters(
                date_from.as_deref(),
                date_to.as_deref(),
                supplier_id,
                &statuses,
                product_id,
                category_id,
                &order_by,
                &order_dir,
            )
            .await?;
        Ok(rows
            .into_iter()
            .map(|(purchase, line_count)| PurchaseMapper::to_list_response(&purchase, line_count))
            .collect())
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn execute_page(
        &self,
        from_date: Option<String>,
        to_date: Option<String>,
        supplier_id: Option<Uuid>,
        status: Option<String>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<String>,
        page: i64,
        size: i64,
        order_by: String,
        order_dir: String,
        action: Option<String>,
    ) -> Result<PageResponse<PurchaseListResponse>, PurchaseError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        if let Some(action) = action {
            let eligible: Vec<String> = match action.to_uppercase().as_str() {
                "EDIT" | "CONFIRM" | "DELETE" => {
                    DRAFT_STATUSES.iter().map(|v| (*v).to_owned()).collect()
                }
                "CANCEL" => CANCELLABLE_STATUSES.iter().map(|v| (*v).to_owned()).collect(),
                _ => {
                    return Err(PurchaseError::Validation(format!(
                        "Unsupported purchase action: {action}"
                    )))
                }
            };
            if let Some(status_value) = status.as_deref() {
                if !status_value.trim().is_empty() && status_value.trim() != "ALL" {
                    let any_eligible = status_value
                        .split(',')
                        .map(str::trim)
                        .filter(|v| !v.is_empty())
                        .any(|v| eligible.iter().any(|e| e == v));
                    if !any_eligible {
                        return Ok(PageResponse::new(Vec::new(), 0, size, page));
                    }
                }
            }
            let rows = self
                .purchase_repository
                .find_all_with_filters(
                    from_date.as_deref(),
                    to_date.as_deref(),
                    supplier_id,
                    &eligible,
                    product_id,
                    category_id,
                    &order_by,
                    &order_dir,
                )
                .await?;
            let term = search
                .as_deref()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(|v| v.to_lowercase());
            let filtered: Vec<PurchaseListResponse> = rows
                .into_iter()
                .filter(|(purchase, _)| match term.as_deref() {
                    None => true,
                    Some(term) => {
                        purchase.purchase_number().value().to_lowercase().contains(term)
                            || purchase.supplier_name().to_lowercase().contains(term)
                    }
                })
                .map(|(purchase, line_count)| {
                    PurchaseMapper::to_list_response(&purchase, line_count)
                })
                .collect();
            let total = filtered.len() as i64;
            let start = (page * size) as usize;
            let content = if start >= filtered.len() {
                Vec::new()
            } else {
                filtered
                    .into_iter()
                    .skip(start)
                    .take(size as usize)
                    .collect()
            };
            return Ok(PageResponse::new(content, total, size, page));
        }

        let statuses = normalize_statuses(status.as_deref());
        let (rows, total) = self
            .purchase_repository
            .find_page_with_filters(
                from_date.as_deref(),
                to_date.as_deref(),
                supplier_id,
                &statuses,
                search.as_deref(),
                product_id,
                category_id,
                page,
                size,
                &order_by,
                &order_dir,
            )
            .await?;
        let content = rows
            .into_iter()
            .map(|(purchase, line_count)| PurchaseMapper::to_list_response(&purchase, line_count))
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}
