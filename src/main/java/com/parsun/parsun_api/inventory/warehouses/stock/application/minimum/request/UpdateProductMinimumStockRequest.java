package com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request;

import jakarta.validation.Valid;
import jakarta.validation.constraints.NotEmpty;
import jakarta.validation.constraints.NotNull;

import java.util.List;

public record UpdateProductMinimumStockRequest(
        @NotNull @NotEmpty(message = "At least one warehouse is required") @Valid List<WarehouseMinimumStockItem> items) {
}
