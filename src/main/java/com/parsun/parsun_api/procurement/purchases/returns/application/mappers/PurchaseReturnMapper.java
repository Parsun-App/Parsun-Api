package com.parsun.parsun_api.procurement.purchases.returns.application.mappers;

import com.parsun.parsun_api.procurement.purchases.returns.application.create.request.CreatePurchaseReturnRequest;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnListResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnProjectionQueryGateway.PurchaseLabels;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLine;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLineAllocation;

import java.util.List;
import java.util.Map;
import java.util.UUID;

public class PurchaseReturnMapper {

    public PurchaseReturnResponse toResponse(PurchaseReturn purchaseReturn,
            PurchaseLabels purchase, Map<UUID, String> warehouseNames) {
        String purchaseNumber = purchase != null ? purchase.number() : "";
        String supplierName = purchase != null ? purchase.supplierName() : "";
        String supplierRif = purchase != null ? purchase.supplierRif() : "";

        List<PurchaseReturnResponse.ReturnLineResponse> lines = purchaseReturn
                .getLines().stream()
                .map(line -> toLineResponse(line, warehouseNames)).toList();

        return new PurchaseReturnResponse(purchaseReturn.getId().value(),
                purchaseReturn.getReturnNumber().value(),
                purchaseReturn.getPurchaseId(), purchaseNumber,
                purchaseReturn.getSupplierId(), supplierName, supplierRif,
                purchaseReturn.getReturnType().name(),
                purchaseReturn.getReason(), purchaseReturn.getTotal(),
                purchaseReturn.getCreatedBy(),
                purchaseReturn.getCreatedByName(),
                purchaseReturn.getCreatedAt(),
                purchaseReturn.getUpdatedAt(), lines);
    }

    public PurchaseReturnListResponse toListResponse(
            PurchaseReturn purchaseReturn, PurchaseLabels purchase) {
        String purchaseNumber = purchase != null ? purchase.number() : "";
        String supplierName = purchase != null ? purchase.supplierName() : "";
        return new PurchaseReturnListResponse(purchaseReturn.getId().value(),
                purchaseReturn.getReturnNumber().value(),
                purchaseReturn.getPurchaseId(), purchaseNumber,
                purchaseReturn.getSupplierId(), supplierName,
                purchaseReturn.getReturnType().name(),
                purchaseReturn.getReason(), purchaseReturn.getTotal(),
                purchaseReturn.getLines().size(),
                purchaseReturn.getCreatedAt());
    }

    private PurchaseReturnResponse.ReturnLineResponse toLineResponse(
            PurchaseReturnLine line, Map<UUID, String> warehouseNames) {
        List<PurchaseReturnResponse.ReturnLineResponse.AllocationResponse> allocations = line
                .getAllocations().stream()
                .map(allocation -> new PurchaseReturnResponse.ReturnLineResponse.AllocationResponse(
                        allocation.getWarehouseId(),
                        warehouseNames.getOrDefault(allocation.getWarehouseId(),
                                ""),
                        allocation.getAllocated()))
                .toList();
        return new PurchaseReturnResponse.ReturnLineResponse(
                line.getPurchaseLineId(), line.getProductId(),
                line.getQuantity(), line.getUnitCost(), line.getSubtotal(),
                allocations);
    }

    public static PurchaseReturnLine toLine(
            CreatePurchaseReturnRequest.ReturnLineRequest request) {
        List<PurchaseReturnLineAllocation> allocations = request.allocations()
                .stream()
                .map(allocation -> PurchaseReturnLineAllocation.create(
                        allocation.warehouseId(), allocation.allocated()))
                .toList();
        return PurchaseReturnLine.create(request.purchaseLineId(),
                request.productId(), request.quantity(), request.unitCost(),
                request.subtotal(), allocations);
    }
}
