package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.math.BigDecimal;

public record SalesReportRow(String groupKey, String groupLabel,
        long invoiceCount, BigDecimal quantity, BigDecimal grossTotal,
        BigDecimal returns, BigDecimal netTotal) {
}
