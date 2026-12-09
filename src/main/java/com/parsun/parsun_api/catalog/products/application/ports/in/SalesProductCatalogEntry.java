package com.parsun.parsun_api.catalog.products.application.ports.in;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

public record SalesProductCatalogEntry(UUID id, String code, String name,
        UUID categoryId, String categoryName, boolean composite, boolean active,
        String photo, BigDecimal customerPrice, BigDecimal totalStock,
        String baseUnit, boolean sellByLot, String lotType, Integer unitsPerLot,
        List<Stock> stock) {
    public SalesProductCatalogEntry {
        stock = List.copyOf(stock);
    }

    public record Stock(UUID warehouseId, String warehouseCode,
            String warehouseName, BigDecimal quantity, BigDecimal reserved,
            BigDecimal available) {
    }
}
