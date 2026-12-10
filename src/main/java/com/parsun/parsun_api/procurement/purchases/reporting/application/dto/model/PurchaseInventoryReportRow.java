package com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model;

import java.math.BigDecimal;

public record PurchaseInventoryReportRow(String productCode, String productName,
        String categoryName, String warehouseName, BigDecimal stock,
        BigDecimal minimumStock, BigDecimal manufacturing, BigDecimal sent,
        BigDecimal receiving, BigDecimal confirmed, BigDecimal returned) {
}
