package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.math.BigDecimal;

public record TopProductReportRow(int rank, String productId, String code,
        String name, long invoiceCount, BigDecimal quantity,
        BigDecimal returnedQuantity, BigDecimal stockQuantity,
        BigDecimal grossTotal, BigDecimal returns, BigDecimal netTotal,
        String baseUnit) {
    public TopProductReportRow(int rank, String productId, String code,
            String name, long invoiceCount, BigDecimal quantity,
            BigDecimal returnedQuantity, BigDecimal stockQuantity,
            BigDecimal grossTotal, BigDecimal returns, BigDecimal netTotal) {
        this(rank, productId, code, name, invoiceCount, quantity,
                returnedQuantity, stockQuantity, grossTotal, returns, netTotal,
                null);
    }
}
