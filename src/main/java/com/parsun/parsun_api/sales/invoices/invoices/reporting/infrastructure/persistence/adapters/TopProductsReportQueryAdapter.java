package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.adapters;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportQueryGateway;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories.TopProductsReportJpaRepository;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Pageable;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.function.Function;

public class TopProductsReportQueryAdapter
        implements
            TopProductsReportQueryGateway {

    private final TopProductsReportJpaRepository repository;

    public TopProductsReportQueryAdapter(
            TopProductsReportJpaRepository repository) {
        this.repository = repository;
    }

    @Override
    public TopProductReportData query(TopProductReportFilter filter) {
        Pageable pageable = filter.limited()
                ? PageRequest.of(0, filter.limit())
                : Pageable.unpaged();

        List<UUID> categoryIds = emptyToNull(filter.categoryIds());
        var page = categoryIds == null
                ? repository.findBestSellers(filter.dateFrom(),
                        filter.dateTo(), pageable)
                : repository.findBestSellersByCategory(filter.dateFrom(),
                        filter.dateTo(), categoryIds, pageable);

        List<TopProductReportRow> rows = page
                .stream().map(this::row).toList();

        List<UUID> productIds = rows.stream()
                .map(row -> UUID.fromString(row.productId())).distinct()
                .toList();
        Map<UUID, BigDecimal> stock = new HashMap<>();
        Map<UUID, String> units = new HashMap<>();
        if (!productIds.isEmpty()) {
            for (Object[] value : repository.stockByProductIds(productIds)) {
                stock.put((UUID) value[0], decimal(value[1]));
            }
            for (Object[] value : repository.unitsByProductIds(productIds)) {
                units.put((UUID) value[0], text(value[1]));
            }
        }

        List<TopProductReportRow> withStock = new java.util.ArrayList<>(
                rows.size());
        int rank = 1;
        for (TopProductReportRow row : rows) {
            UUID productId = UUID.fromString(row.productId());
            withStock.add(new TopProductReportRow(rank++, row.productId(),
                    row.code(), row.name(), row.invoiceCount(), row.quantity(),
                    row.returnedQuantity(),
                    stock.getOrDefault(productId, BigDecimal.ZERO),
                    row.grossTotal(), row.returns(), row.netTotal(),
                    units.get(productId)));
        }

        return new TopProductReportData(LocalDateTime.now(),
                filter.dateFrom(), filter.dateTo(), filter.limit(), withStock,
                totals(withStock));
    }

    private TopProductReportRow row(Object[] values) {
        BigDecimal gross = decimal(values[6]);
        BigDecimal returns = decimal(values[7]);
        return new TopProductReportRow(0, text(values[0]), text(values[1]),
                text(values[2]), longValue(values[3]), decimal(values[4]),
                decimal(values[5]), null, gross, returns,
                gross.subtract(returns));
    }

    private static TopProductReportData.Totals totals(
            List<TopProductReportRow> rows) {
        return new TopProductReportData.Totals(rows.size(),
                sum(rows, TopProductReportRow::quantity),
                sum(rows, TopProductReportRow::returnedQuantity),
                sum(rows, TopProductReportRow::grossTotal),
                sum(rows, TopProductReportRow::returns),
                sum(rows, TopProductReportRow::netTotal));
    }

    private static BigDecimal sum(List<TopProductReportRow> rows,
            Function<TopProductReportRow, BigDecimal> value) {
        return rows.stream().map(value).reduce(BigDecimal.ZERO,
                BigDecimal::add);
    }

    private static String text(Object value) {
        return value == null ? "" : value.toString();
    }

    private static long longValue(Object value) {
        return ((Number) value).longValue();
    }

    private static List<UUID> emptyToNull(List<UUID> values) {
        return values == null || values.isEmpty() ? null : values;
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
