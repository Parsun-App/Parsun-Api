package com.parsun.parsun_api.inventory.warehouses.reporting.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.UUID;

public record MovementReportResponse(UUID movementId, String warehouseName,
        String productName, String sku, String movementType,
        BigDecimal quantity, BigDecimal previousStock, BigDecimal newStock,
        String baseUnit, String notes, LocalDateTime createdAt) {
    public MovementReportResponse(UUID movementId, String warehouseName,
            String productName, String sku, String movementType,
            BigDecimal quantity, BigDecimal previousStock,
            BigDecimal newStock, String notes, LocalDateTime createdAt) {
        this(movementId, warehouseName, productName, sku, movementType,
                quantity, previousStock, newStock, null, notes, createdAt);
    }
}
