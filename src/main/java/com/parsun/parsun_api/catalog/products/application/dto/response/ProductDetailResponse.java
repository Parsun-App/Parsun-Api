package com.parsun.parsun_api.catalog.products.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.List;

public record ProductDetailResponse(String id, String code, String name,
        String description, String categoryId, String categoryName,
        boolean composite, boolean active, boolean deletable, String photo,
        BigDecimal purchasePrice, BigDecimal taxRate, String baseUnit,
        boolean sellByLot, String lotType, Integer unitsPerLot,
        List<ComponentResponse> components,
        List<ProductPriceDetailResponse> productPrices, LocalDateTime createdAt,
        LocalDateTime updatedAt) {
    public record ComponentResponse(String id, String componentProductId,
            String componentProductCode, String componentProductName,
            BigDecimal quantity) {
    }
}
