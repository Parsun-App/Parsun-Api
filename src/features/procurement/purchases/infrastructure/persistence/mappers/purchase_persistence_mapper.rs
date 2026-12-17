use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::entity::purchase_line::PurchaseLine;
use crate::features::procurement::purchases::domain::entity::purchase_line_allocation::PurchaseLineAllocation;
use crate::features::procurement::purchases::domain::valueobjects::payment_type::PaymentType;
use crate::features::procurement::purchases::domain::valueobjects::purchase_id::PurchaseId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_line_allocation_id::PurchaseLineAllocationId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_line_id::PurchaseLineId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_number::PurchaseNumber;
use crate::features::procurement::purchases::domain::valueobjects::purchase_status::PurchaseStatus;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_entity::PurchaseRow;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_line_entity::PurchaseLineJoinRow;

pub struct PurchasePersistenceMapper;

impl PurchasePersistenceMapper {
    pub fn to_domain(row: PurchaseRow, lines: Vec<PurchaseLine>) -> Purchase {
        Purchase::reconstitute(
            PurchaseId::of(row.id),
            PurchaseNumber::reconstitute(row.purchase_number),
            row.supplier_id,
            row.supplier_name.unwrap_or_default(),
            row.supplier_rif.unwrap_or_default(),
            row.created_by.unwrap_or_default(),
            row.created_by_name.unwrap_or_default(),
            PurchaseStatus::from_db(&row.status),
            PaymentType::parse(row.payment_type.as_deref().unwrap_or("CREDIT"))
                .unwrap_or(PaymentType::Credit),
            row.issue_date,
            row.due_date,
            row.returned_total,
            row.return_status,
            row.notes,
            row.subtotal,
            row.confirmed_at,
            row.cancelled_at,
            row.cancelled_reason,
            lines,
            row.created_at,
            row.updated_at,
        )
    }

    pub fn lines_from_join_rows(rows: Vec<PurchaseLineJoinRow>) -> Vec<PurchaseLine> {
        let mut lines: Vec<PurchaseLine> = Vec::new();
        let mut index: Vec<uuid::Uuid> = Vec::new();
        let mut allocations: Vec<Vec<PurchaseLineAllocation>> = Vec::new();
        for row in rows {
            let position = match index.iter().position(|id| *id == row.line_id) {
                Some(position) => position,
                None => {
                    lines.push(PurchaseLine::reconstitute(
                        PurchaseLineId::of(row.line_id),
                        row.product_id,
                        row.product_name.unwrap_or_default(),
                        row.product_code.unwrap_or_default(),
                        row.quantity,
                        row.unit_cost,
                        row.line_total,
                        row.sell_by_lot,
                        row.lot_type,
                        row.units_per_lot,
                        row.base_quantity,
                        Vec::new(),
                    ));
                    index.push(row.line_id);
                    allocations.push(Vec::new());
                    index.len() - 1
                }
            };
            if let (Some(allocation_id), Some(warehouse_id), Some(quantity)) =
                (row.allocation_id, row.warehouse_id, row.allocation_quantity)
            {
                allocations[position].push(PurchaseLineAllocation::reconstitute(
                    PurchaseLineAllocationId::new(allocation_id),
                    warehouse_id,
                    quantity,
                ));
            }
        }
        lines
            .into_iter()
            .enumerate()
            .map(|(position, line)| {
                let line_allocations = std::mem::take(&mut allocations[position]);
                PurchaseLine::reconstitute(
                    line.id(),
                    line.product_id(),
                    line.product_name().to_owned(),
                    line.product_code().to_owned(),
                    line.quantity(),
                    line.unit_cost(),
                    line.line_total(),
                    line.sell_by_lot(),
                    line.lot_type().map(str::to_owned),
                    line.units_per_lot(),
                    line.base_quantity(),
                    line_allocations,
                )
            })
            .collect()
    }
}
