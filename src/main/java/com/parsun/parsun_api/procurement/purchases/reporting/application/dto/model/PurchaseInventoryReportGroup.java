package com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model;

import java.math.BigDecimal;
import java.util.List;

public record PurchaseInventoryReportGroup(String productCode,
        String productName, String categoryName, BigDecimal stock,
        BigDecimal minimumStock, BigDecimal manufacturing, BigDecimal sent,
        BigDecimal receiving, BigDecimal confirmed, BigDecimal returned,
        List<PurchaseInventoryReportRow> warehouses) {

    public PurchaseInventoryReportGroup {
        warehouses = List.copyOf(warehouses);
    }
}
