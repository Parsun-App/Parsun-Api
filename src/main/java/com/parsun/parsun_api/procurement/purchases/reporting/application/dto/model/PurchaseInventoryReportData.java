package com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public record PurchaseInventoryReportData(List<PurchaseInventoryReportRow> rows,
        Totals totals) {

    public PurchaseInventoryReportData {
        rows = List.copyOf(rows);
    }

    public List<PurchaseInventoryReportGroup> groups() {
        Map<String, List<PurchaseInventoryReportRow>> byProduct = new LinkedHashMap<>();
        for (PurchaseInventoryReportRow row : rows) {
            String key = row.productCode() + "|" + row.productName() + "|"
                    + row.categoryName();
            byProduct.computeIfAbsent(key, ignored -> new ArrayList<>()).add(row);
        }
        List<PurchaseInventoryReportGroup> groups = new ArrayList<>(
                byProduct.size());
        for (List<PurchaseInventoryReportRow> warehouses : byProduct.values()) {
            PurchaseInventoryReportRow first = warehouses.get(0);
            groups.add(new PurchaseInventoryReportGroup(first.productCode(),
                    first.productName(), first.categoryName(),
                    sum(warehouses, PurchaseInventoryReportRow::stock),
                    sum(warehouses, PurchaseInventoryReportRow::minimumStock),
                    sum(warehouses, PurchaseInventoryReportRow::manufacturing),
                    sum(warehouses, PurchaseInventoryReportRow::sent),
                    sum(warehouses, PurchaseInventoryReportRow::receiving),
                    sum(warehouses, PurchaseInventoryReportRow::confirmed),
                    sum(warehouses, PurchaseInventoryReportRow::returned),
                    warehouses));
        }
        return groups;
    }

    private static BigDecimal sum(List<PurchaseInventoryReportRow> rows,
            java.util.function.Function<PurchaseInventoryReportRow, BigDecimal> extractor) {
        return rows.stream().map(extractor)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
    }

    public record Totals(BigDecimal stock, BigDecimal minimumStock,
            BigDecimal manufacturing, BigDecimal sent, BigDecimal receiving,
            BigDecimal confirmed, BigDecimal returned) {
    }
}
