package com.parsun.parsun_api.procurement.purchases.application.dto.response;

import java.math.BigDecimal;
import java.util.List;

public record PurchaseProductResponse(String id, String code, String name,
        String categoryId, String categoryName, boolean active,
        String baseUnit, boolean sellByLot, String lotType,
        Integer unitsPerLot, BigDecimal stock,
        List<WarehouseStockItem> stockItems, BigDecimal purchasePrice) {
    public record WarehouseStockItem(String warehouseId, String warehouseCode,
            String warehouseName, BigDecimal quantity, BigDecimal reserved,
            BigDecimal available) {
    }
}
