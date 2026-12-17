use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::inbound::purchase_document_filter::PurchaseDocumentFilter;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_row::PurchaseDocumentRow;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_snapshot::PurchaseDocumentSnapshot;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;

#[allow(async_fn_in_trait)]
pub trait PurchaseDocumentQuery {
    async fn find(&self, id: Uuid) -> Result<PurchaseDocumentSnapshot, PurchaseError>;
    async fn find_all(&self, filter: PurchaseDocumentFilter) -> Result<Vec<PurchaseDocumentRow>, PurchaseError>;
}
