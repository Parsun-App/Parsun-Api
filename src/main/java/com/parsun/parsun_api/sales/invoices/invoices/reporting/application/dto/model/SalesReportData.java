package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.util.List;

public record SalesReportData(LocalDateTime generatedAt, LocalDate from,
        LocalDate to, String mode, List<SalesReportRow> rows,
        List<SalesReportDetailLine> details, Totals totals) {

    public SalesReportData {
        rows = List.copyOf(rows);
        details = List.copyOf(details);
    }

    public List<SalesReportDetailLine> detailsFor(String groupKey) {
        return details.stream()
                .filter(detail -> detail.groupKey().equals(groupKey)).toList();
    }

    public java.util.Map<String, List<SalesReportDetailLine>> detailsByGroup() {
        return details.stream().collect(java.util.stream.Collectors
                .groupingBy(SalesReportDetailLine::groupKey));
    }

    public record Totals(long groups, BigDecimal quantity,
            BigDecimal returnedQuantity, BigDecimal grossTotal,
            BigDecimal returns, BigDecimal netTotal) {
    }
}
