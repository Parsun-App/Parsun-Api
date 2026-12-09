package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model;

import java.time.LocalDate;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

public record SalesReportFilter(LocalDate dateFrom, LocalDate dateTo,
        List<UUID> customerIds, String mode) {

    public SalesReportFilter {
        customerIds = customerIds == null ? null : List.copyOf(customerIds);
        mode = mode(mode);
    }

    private static String mode(String value) {
        if (value == null || value.isBlank()) {
            return "SIMPLE";
        }
        String normalized = value.toUpperCase(Locale.ROOT);
        return "DETAILED".equals(normalized) ? "DETAILED" : "SIMPLE";
    }

    public boolean detailed() {
        return "DETAILED".equals(mode);
    }
}
