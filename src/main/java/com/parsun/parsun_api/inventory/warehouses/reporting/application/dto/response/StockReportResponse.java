package com.parsun.parsun_api.inventory.warehouses.reporting.application.dto.response;

import java.math.BigDecimal;

public record StockReportResponse(String warehouseName, String productName,
        String sku, String categoryName, BigDecimal quantity, String baseUnit,
        String status) {
    public StockReportResponse(String warehouseName, String productName,
            String sku, String categoryName, BigDecimal quantity,
            String status) {
        this(warehouseName, productName, sku, categoryName, quantity, null,
                status);
    }
}
