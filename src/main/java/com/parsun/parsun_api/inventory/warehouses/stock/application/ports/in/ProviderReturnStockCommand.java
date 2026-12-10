package com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in;

import java.math.BigDecimal;
import java.util.List;
import java.util.Objects;
import java.util.UUID;

public record ProviderReturnStockCommand(UUID returnId, String returnNumber,
        String userName, List<Allocation> allocations) {
    public ProviderReturnStockCommand {
        Objects.requireNonNull(returnId);
        Objects.requireNonNull(returnNumber);
        allocations = List.copyOf(allocations);
    }

    public record Allocation(UUID warehouseId, UUID productId,
            BigDecimal quantity) {
        public Allocation {
            Objects.requireNonNull(warehouseId);
            Objects.requireNonNull(productId);
            if (quantity == null || quantity.signum() <= 0) {
                throw new IllegalArgumentException(
                        "Stock quantity must be positive");
            }
        }
    }
}
