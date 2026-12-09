package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.math.BigDecimal;

public record SalesReportDetailLine(String groupKey, String code, String label,
        long invoiceCount, BigDecimal quantity, BigDecimal returnedQuantity,
        BigDecimal grossTotal, BigDecimal returns, BigDecimal netTotal,
        String baseUnit) {
    public SalesReportDetailLine(String groupKey, String code, String label,
            long invoiceCount, BigDecimal quantity, BigDecimal returnedQuantity,
            BigDecimal grossTotal, BigDecimal returns, BigDecimal netTotal) {
        this(groupKey, code, label, invoiceCount, quantity, returnedQuantity,
                grossTotal, returns, netTotal, null);
    }
}
