package com.parsun.parsun_api.procurement.purchases.application.mappers;

import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway.Warehouse;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway.Stock;

import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseDetailResponse;
import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseListResponse;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLine;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

public class PurchaseMapper {

    private PurchaseMapper() {
    }

    public static PurchaseDetailResponse toDetailResponse(Purchase purchase) {
        return toDetailResponse(purchase, Collections.emptyMap(),
                Collections.emptyMap(), java.math.BigDecimal.ZERO);
    }

    public static PurchaseDetailResponse toDetailResponse(Purchase purchase,
            Map<UUID, Warehouse> allWarehouses,
            Map<UUID, List<Stock>> stockByProductId) {
        return toDetailResponse(purchase, allWarehouses, stockByProductId,
                java.math.BigDecimal.ZERO);
    }

    public static PurchaseDetailResponse toDetailResponse(Purchase purchase,
            Map<UUID, Warehouse> allWarehouses,
            Map<UUID, List<Stock>> stockByProductId,
            java.math.BigDecimal paidAmount) {
        return toDetailResponse(purchase, allWarehouses, stockByProductId,
                paidAmount, Collections.emptyMap());
    }

    public static PurchaseDetailResponse toDetailResponse(Purchase purchase,
            Map<UUID, Warehouse> allWarehouses,
            Map<UUID, List<Stock>> stockByProductId,
            java.math.BigDecimal paidAmount,
            Map<UUID, java.math.BigDecimal> returnedByLine) {
        List<PurchaseDetailResponse.LineDetailResponse> lineResponses = purchase
                .getLines().stream().map(line -> toLineDetailResponse(line,
                        allWarehouses, stockByProductId, returnedByLine))
                .toList();
        java.math.BigDecimal subtotal = purchase.getSubtotal() != null
                ? purchase.getSubtotal()
                : java.math.BigDecimal.ZERO;
        java.math.BigDecimal returned = purchase.getReturnedTotal() != null
                ? purchase.getReturnedTotal()
                : java.math.BigDecimal.ZERO;
        java.math.BigDecimal paid = paidAmount != null ? paidAmount
                : java.math.BigDecimal.ZERO;
        java.math.BigDecimal balance = subtotal.subtract(returned)
                .subtract(paid).max(java.math.BigDecimal.ZERO);

        return new PurchaseDetailResponse(purchase.getId().value(),
                purchase.getPurchaseNumber().value(), purchase.getSupplierId(),
                purchase.getSupplierName(), purchase.getSupplierRif(),
                purchase.getCreatedBy(), purchase.getCreatedByName(),
                effectiveStatus(purchase),
                purchase.getPaymentType() != null
                        ? purchase.getPaymentType().name()
                        : null,
                purchase.getIssueDate(), purchase.getDueDate(),
                purchase.getNotes(), subtotal, returned, paid,
                balance, purchase.getConfirmedAt(), purchase.getCancelledAt(),
                purchase.getCancelledReason(), purchase.getCreatedAt(),
                purchase.getUpdatedAt(), lineResponses);
    }

    public static PurchaseListResponse toListResponse(Purchase purchase) {
        return new PurchaseListResponse(purchase.getId().value(),
                purchase.getPurchaseNumber().value(), purchase.getSupplierId(),
                purchase.getSupplierName(), effectiveStatus(purchase),
                purchase.getPaymentType() != null
                        ? purchase.getPaymentType().name()
                        : null,
                purchase.getIssueDate(), purchase.getDueDate(),
                purchase.getSubtotal(), purchase.getLines().size(),
                purchase.getCreatedAt());
    }

    private static String effectiveStatus(Purchase purchase) {
        String returnStatus = purchase.getReturnStatus();
        if ("FULLY_RETURNED".equals(returnStatus)) {
            return "CANCELLED";
        }
        return returnStatus != null && !returnStatus.isBlank()
                ? returnStatus
                : purchase.getStatus().name();
    }

    private static PurchaseDetailResponse.LineDetailResponse toLineDetailResponse(
            PurchaseLine line, Map<UUID, Warehouse> allWarehouses,
            Map<UUID, List<Stock>> stockByProductId,
            Map<UUID, java.math.BigDecimal> returnedByLine) {

        List<PurchaseDetailResponse.LineDetailResponse.AllocationDetail> allocationDetails = line
                .getAllocations().stream().map(a -> {
                    Warehouse w = allWarehouses.get(a.getWarehouseId());
                    return new PurchaseDetailResponse.LineDetailResponse.AllocationDetail(
                            a.getWarehouseId(), w != null ? w.code() : "",
                            w != null ? w.name() : "", a.getQuantity());
                }).toList();

        List<PurchaseDetailResponse.LineDetailResponse.StockItemDetail> stockItems = buildStockItems(
                line.getProductId(), allWarehouses, stockByProductId);

        return new PurchaseDetailResponse.LineDetailResponse(
                line.getId().value(), line.getProductId(),
                line.getProductName(), line.getProductCode(),
                line.getQuantity(), line.getUnitCost(), line.getLineTotal(),
                line.isSellByLot(), line.getLotType(), line.getUnitsPerLot(),
                line.getBaseQuantity(),
                returnedByLine.getOrDefault(line.getId().value(),
                        java.math.BigDecimal.ZERO),
                allocationDetails, stockItems);
    }

    private static List<PurchaseDetailResponse.LineDetailResponse.StockItemDetail> buildStockItems(
            UUID productId, Map<UUID, Warehouse> allWarehouses,
            Map<UUID, List<Stock>> stockByProductId) {

        Map<UUID, Stock> stockByWarehouse = stockByProductId
                .getOrDefault(productId, Collections.emptyList()).stream()
                .collect(java.util.stream.Collectors.toMap(Stock::warehouseId,
                        s -> s, (a, b) -> a));

        List<PurchaseDetailResponse.LineDetailResponse.StockItemDetail> result = new ArrayList<>();
        for (Map.Entry<UUID, Warehouse> entry : allWarehouses.entrySet()) {
            Warehouse warehouse = entry.getValue();
            Stock stock = stockByWarehouse.get(entry.getKey());
            java.math.BigDecimal quantity = stock != null
                    ? stock.quantity()
                    : java.math.BigDecimal.ZERO;
            java.math.BigDecimal reserved = stock != null
                    ? stock.reserved()
                    : java.math.BigDecimal.ZERO;
            java.math.BigDecimal available = stock != null
                    ? stock.available()
                    : java.math.BigDecimal.ZERO;
            result.add(
                    new PurchaseDetailResponse.LineDetailResponse.StockItemDetail(
                            warehouse.id(), warehouse.code(), warehouse.name(),
                            quantity, reserved, available));
        }
        return result;
    }
}
