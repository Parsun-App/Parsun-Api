use uuid::Uuid;

use crate::features::procurement::purchases::application::list::use_case::list_purchases_use_case::normalize_statuses;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_filter::PurchaseDocumentFilter;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_query::PurchaseDocumentQuery;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_row::PurchaseDocumentRow;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_snapshot::{
    PurchaseDocumentLine, PurchaseDocumentSnapshot,
};
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_repository::PurchaseRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;

pub struct PurchaseDocumentQueryService<R> {
    repository: R,
}

impl<R: PurchaseRepository> PurchaseDocumentQueryService<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: PurchaseRepository> PurchaseDocumentQuery for PurchaseDocumentQueryService<R> {
    async fn find(&self, id: Uuid) -> Result<PurchaseDocumentSnapshot, PurchaseError> {
        let purchase = self
            .repository
            .find_by_id(PurchaseId::of(id))
            .await?
            .ok_or(PurchaseError::NotFound(id))?;
        let lines = purchase
            .lines()
            .iter()
            .map(|line| PurchaseDocumentLine {
                product_code: line.product_code().to_owned(),
                product_name: line.product_name().to_owned(),
                quantity: line.quantity(),
                unit_cost: line.unit_cost(),
                subtotal: line.line_total(),
                sell_by_lot: line.sell_by_lot(),
                lot_type: line.lot_type().map(str::to_owned),
                units_per_lot: line.units_per_lot(),
                base_quantity: line.base_quantity(),
            })
            .collect();
        Ok(PurchaseDocumentSnapshot {
            id: purchase.id().value(),
            purchase_number: purchase.purchase_number().value().to_owned(),
            supplier_name: purchase.supplier_name().to_owned(),
            supplier_rif: purchase.supplier_rif().to_owned(),
            status: purchase.effective_status(),
            notes: purchase.notes().map(str::to_owned),
            cancelled_reason: purchase.cancelled_reason().map(str::to_owned),
            created_at: purchase.created_at().to_owned(),
            subtotal: purchase.subtotal(),
            lines,
        })
    }

    async fn find_all(
        &self,
        filter: PurchaseDocumentFilter,
    ) -> Result<Vec<PurchaseDocumentRow>, PurchaseError> {
        let statuses = normalize_statuses(filter.status.as_deref());
        let rows = self
            .repository
            .find_all_with_filters(
                filter.date_from.as_deref(),
                filter.date_to.as_deref(),
                filter.supplier_id,
                &statuses,
                filter.product_id,
                filter.category_id,
                "createdAt",
                "desc",
            )
            .await?;
        Ok(rows
            .into_iter()
            .map(|(purchase, _)| PurchaseDocumentRow {
                id: purchase.id().value(),
                purchase_number: purchase.purchase_number().value().to_owned(),
                supplier_name: purchase.supplier_name().to_owned(),
                status: purchase.effective_status(),
                subtotal: purchase.subtotal(),
                created_at: purchase.created_at().to_owned(),
            })
            .collect())
    }
}
