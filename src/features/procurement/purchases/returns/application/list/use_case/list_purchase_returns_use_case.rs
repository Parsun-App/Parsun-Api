use crate::features::procurement::purchases::returns::application::dto::response::purchase_return_list_response::PurchaseReturnListResponse;
use crate::features::procurement::purchases::returns::application::ports::out::purchase_return_projection_query_gateway::PurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::returns::application::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::features::procurement::purchases::returns::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::returns::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::shared::dto::PageResponse;

pub struct ListPurchaseReturnsUseCase<RR, P> {
    return_repository: RR,
    responses: PurchaseReturnResponseAssembler<P>,
}

impl<RR, P> ListPurchaseReturnsUseCase<RR, P>
where
    RR: PurchaseReturnRepository,
    P: PurchaseReturnProjectionQueryGateway,
{
    pub fn new(
        return_repository: RR,
        responses: PurchaseReturnResponseAssembler<P>,
    ) -> Self {
        Self {
            return_repository,
            responses,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn execute_page(
        &self,
        date_from: Option<String>,
        date_to: Option<String>,
        supplier_id: Option<uuid::Uuid>,
        purchase_id: Option<uuid::Uuid>,
        search: Option<String>,
        return_type: Option<String>,
        page: i64,
        size: i64,
        order_by: String,
        order_dir: String,
    ) -> Result<PageResponse<PurchaseReturnListResponse>, PurchaseReturnError> {
        let page = page.max(0);
        let size = if size <= 0 { 10 } else { size.min(100) };
        let (rows, total) = self
            .return_repository
            .find_page_with_filters(
                date_from.as_deref(),
                date_to.as_deref(),
                supplier_id,
                purchase_id,
                search.as_deref(),
                return_type.as_deref(),
                page,
                size,
                &order_by,
                &order_dir,
            )
            .await?;
        let mut content = Vec::with_capacity(rows.len());
        for (purchase_return, line_count) in rows {
            content.push(
                self.responses
                    .to_list_response(&purchase_return, line_count)
                    .await?,
            );
        }
        Ok(PageResponse::new(content, total, size, page))
    }
}
