use uuid::Uuid;

use crate::features::procurement::purchases::application::ports::inbound::purchase_document_filter::PurchaseDocumentFilter;
use crate::features::procurement::purchases::application::ports::inbound::purchase_document_query::PurchaseDocumentQuery;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_data::{
    PurchaseReportData, PurchaseReportLine,
};
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_filter::PurchaseReportFilter;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_report_row::PurchaseReportRow;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_report_query_gateway::PurchaseReportQueryGateway;

pub struct PurchaseDocumentQueryAdapter<Q> {
    query: Q,
}

impl<Q> PurchaseDocumentQueryAdapter<Q> {
    pub fn new(query: Q) -> Self {
        Self { query }
    }
}

impl<Q: PurchaseDocumentQuery> PurchaseReportQueryGateway for PurchaseDocumentQueryAdapter<Q> {
    async fn find(&self, id: Uuid) -> Result<PurchaseReportData, PurchaseError> {
        let data = self.query.find(id).await?;
        let lines = data
            .lines
            .into_iter()
            .map(|line| PurchaseReportLine {
                product_code: line.product_code,
                product_name: line.product_name,
                quantity: line.quantity,
                unit_cost: line.unit_cost,
                subtotal: line.subtotal,
                sell_by_lot: line.sell_by_lot,
                lot_type: line.lot_type,
                units_per_lot: line.units_per_lot,
                base_quantity: line.base_quantity,
            })
            .collect();
        Ok(PurchaseReportData {
            id: data.id,
            purchase_number: data.purchase_number,
            supplier_name: data.supplier_name,
            supplier_rif: data.supplier_rif,
            status: data.status,
            notes: data.notes,
            cancelled_reason: data.cancelled_reason,
            created_at: data.created_at,
            subtotal: data.subtotal,
            lines,
        })
    }

    async fn find_all(
        &self,
        filter: &PurchaseReportFilter,
    ) -> Result<Vec<PurchaseReportRow>, PurchaseError> {
        let rows = self
            .query
            .find_all(PurchaseDocumentFilter {
                date_from: filter.date_from.clone(),
                date_to: filter.date_to.clone(),
                supplier_id: filter.supplier_id,
                status: filter.status.clone(),
                product_id: filter.product_id,
                category_id: filter.category_id,
            })
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| PurchaseReportRow {
                id: row.id,
                purchase_number: row.purchase_number,
                supplier_name: row.supplier_name,
                status: row.status,
                subtotal: row.subtotal,
                created_at: row.created_at,
            })
            .collect())
    }
}
