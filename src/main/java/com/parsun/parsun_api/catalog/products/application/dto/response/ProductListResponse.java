package com.parsun.parsun_api.catalog.products.application.dto.response;

import java.math.BigDecimal;
import java.util.List;

public record ProductListResponse(String id, String code, String name,
        String categoryId, String categoryName, boolean composite,
        boolean active, BigDecimal purchasePrice, BigDecimal taxRate,
        String baseUnit, boolean sellByLot, String lotType, Integer unitsPerLot,
        List<ProductPriceListItem> productPrices, boolean deletable,
        boolean lowStock) {
    public record ProductPriceListItem(String priceTypeId, BigDecimal price) {
    }
}
