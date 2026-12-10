package com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request;

import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.NotNull;

import java.math.BigDecimal;
import java.util.UUID;

public record WarehouseMinimumStockItem(
        @NotNull(message = "Warehouse ID is required") UUID warehouseId,
        @NotNull(message = "Minimum stock is required") @DecimalMin(value = "0.0", message = "Minimum stock cannot be negative") BigDecimal minimumStock) {
}
