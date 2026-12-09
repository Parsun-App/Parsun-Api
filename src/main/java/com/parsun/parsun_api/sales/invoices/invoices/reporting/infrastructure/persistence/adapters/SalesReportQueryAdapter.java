package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.adapters;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportDetailLine;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportQueryGateway;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories.SalesReportJpaRepository;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.function.Function;

public class SalesReportQueryAdapter implements SalesReportQueryGateway {

    private final SalesReportJpaRepository repository;

    public SalesReportQueryAdapter(SalesReportJpaRepository repository) {
        this.repository = repository;
    }

    @Override
    public SalesReportData query(SalesReportFilter filter) {
        List<UUID> customerIds = emptyToNull(filter.customerIds());

        List<SalesReportRow> rows = repository
                .aggregateByCustomer(filter.dateFrom(), filter.dateTo(),
                        customerIds)
                .stream().map(this::customerRow).toList();

        List<SalesReportDetailLine> details = filter.detailed()
                ? details(filter, customerIds)
                : List.of();

        return new SalesReportData(LocalDateTime.now(), filter.dateFrom(),
                filter.dateTo(), filter.mode(), rows, details,
                totals(rows, details));
    }

    private List<SalesReportDetailLine> details(SalesReportFilter filter,
            List<UUID> customerIds) {
        List<Object[]> rows = repository.detailByCustomerProduct(
                filter.dateFrom(), filter.dateTo(), customerIds);
        List<UUID> productIds = rows.stream()
                .map(values -> (UUID) values[1]).distinct().toList();
        Map<UUID, String> units = units(productIds);
        return rows.stream()
                .map(values -> productDetail(values,
                        units.get((UUID) values[1])))
                .toList();
    }

    private Map<UUID, String> units(List<UUID> productIds) {
        Map<UUID, String> units = new HashMap<>();
        if (productIds.isEmpty()) {
            return units;
        }
        for (Object[] value : repository.unitsByProductIds(productIds)) {
            units.put((UUID) value[0], text(value[1]));
        }
        return units;
    }

    private SalesReportRow customerRow(Object[] values) {
        BigDecimal gross = decimal(values[4]);
        BigDecimal returns = decimal(values[5]);
        return new SalesReportRow(text(values[0]), text(values[1]),
                longValue(values[2]), decimal(values[3]), gross, returns,
                gross.subtract(returns));
    }

    private SalesReportDetailLine productDetail(Object[] values,
            String baseUnit) {
        BigDecimal gross = decimal(values[7]);
        BigDecimal returns = decimal(values[8]);
        return new SalesReportDetailLine(text(values[0]), text(values[2]),
                text(values[3]), longValue(values[4]), decimal(values[5]),
                decimal(values[6]), gross, returns,
                gross.subtract(returns), baseUnit);
    }

    private static SalesReportData.Totals totals(List<SalesReportRow> rows,
            List<SalesReportDetailLine> details) {
        BigDecimal quantity = sum(rows, SalesReportRow::quantity);
        BigDecimal grossTotal = sum(rows, SalesReportRow::grossTotal);
        BigDecimal returns = sum(rows, SalesReportRow::returns);
        BigDecimal returnedQuantity = details.stream()
                .map(SalesReportDetailLine::returnedQuantity)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
        return new SalesReportData.Totals(rows.size(), quantity,
                returnedQuantity, grossTotal, returns,
                grossTotal.subtract(returns));
    }

    private static List<UUID> emptyToNull(List<UUID> values) {
        return values == null || values.isEmpty() ? null : values;
    }

    private static BigDecimal sum(List<SalesReportRow> rows,
            Function<SalesReportRow, BigDecimal> value) {
        return rows.stream().map(value).reduce(BigDecimal.ZERO,
                BigDecimal::add);
    }

    private static String text(Object value) {
        return value == null ? "" : value.toString();
    }

    private static long longValue(Object value) {
        return ((Number) value).longValue();
    }

    private static BigDecimal decimal(Object value) {
        if (value == null) {
            return BigDecimal.ZERO;
        }
        if (value instanceof BigDecimal decimal) {
            return decimal;
        }
        return new BigDecimal(value.toString());
    }
}
