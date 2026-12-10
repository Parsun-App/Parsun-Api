package com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model;

import java.util.List;
import java.util.UUID;

public record PurchaseInventoryReportFilter(List<UUID> warehouseIds,
        List<UUID> categoryIds, String search) {

    public PurchaseInventoryReportFilter {
        warehouseIds = warehouseIds == null ? List.of() : List.copyOf(warehouseIds);
        categoryIds = categoryIds == null ? List.of() : List.copyOf(categoryIds);
        search = search == null ? "" : search.trim();
    }
}
