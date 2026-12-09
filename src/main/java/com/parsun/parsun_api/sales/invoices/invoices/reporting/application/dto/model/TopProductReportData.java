package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.util.List;

public record TopProductReportData(LocalDateTime generatedAt, LocalDate from,
        LocalDate to, Integer limit, List<TopProductReportRow> rows,
        Totals totals) {

    public TopProductReportData {
        rows = List.copyOf(rows);
    }

    public record Totals(long products, BigDecimal quantity,
            BigDecimal returnedQuantity, BigDecimal grossTotal,
            BigDecimal returns, BigDecimal netTotal) {
    }
}
