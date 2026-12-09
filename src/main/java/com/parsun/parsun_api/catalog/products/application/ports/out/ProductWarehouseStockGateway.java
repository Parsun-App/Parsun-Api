package com.parsun.parsun_api.catalog.products.application.ports.out;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.List;
import java.util.UUID;

public interface ProductWarehouseStockGateway {
    List<Stock> findByProductId(UUID productId);
    record Stock(UUID warehouseId, String warehouseCode, String warehouseName,
            boolean warehouseExists, BigDecimal quantity, BigDecimal reserved,
            BigDecimal available, BigDecimal minimumStock,
            LocalDateTime lastMovementAt) {
        public Stock(UUID warehouseId, String warehouseCode,
                String warehouseName, boolean warehouseExists,
                BigDecimal quantity, BigDecimal reserved, BigDecimal available,
                LocalDateTime lastMovementAt) {
            this(warehouseId, warehouseCode, warehouseName, warehouseExists,
                    quantity, reserved, available, BigDecimal.ZERO,
                    lastMovementAt);
        }
    }
}
