package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.time.LocalDate;
import java.util.List;
import java.util.UUID;

public record TopProductReportFilter(LocalDate dateFrom, LocalDate dateTo,
        List<UUID> categoryIds, Integer limit) {

    public TopProductReportFilter {
        categoryIds = categoryIds == null ? null : List.copyOf(categoryIds);
        if (limit != null && limit <= 0) {
            limit = null;
        }
    }

    public boolean limited() {
        return limit != null;
    }
}
