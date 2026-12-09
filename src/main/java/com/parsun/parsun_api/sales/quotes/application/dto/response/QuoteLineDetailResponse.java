package com.parsun.parsun_api.sales.quotes.application.dto.response;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

public record QuoteLineDetailResponse(UUID id, UUID productId,
        String productName, String productCode, BigDecimal quantity,
        BigDecimal unitPrice, BigDecimal lineTotal, boolean sellByLot,
        String lotType, Integer unitsPerLot, BigDecimal baseQuantity,
        List<QuoteAllocationDetailResponse> allocations,
        List<WarehouseStockInfoResponse> warehouseStocks) {
}
