package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.persistence.adapters;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportRow;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportQueryGateway;
import org.springframework.jdbc.core.namedparam.MapSqlParameterSource;
import org.springframework.jdbc.core.namedparam.NamedParameterJdbcTemplate;
import org.springframework.stereotype.Repository;

import java.math.BigDecimal;
import java.nio.ByteBuffer;
import java.util.List;
import java.util.Locale;
import java.util.UUID;

@Repository
public class JdbcPurchaseInventoryReportQueryAdapter
        implements
            PurchaseInventoryReportQueryGateway {

    private static final String QUERY = """
            WITH report_keys AS (
                SELECT warehouse_id, product_id FROM warehouse_stock
                UNION
                SELECT pla.warehouse_id, pl.product_id
                  FROM purchase_line_allocations pla
                  JOIN purchase_lines pl ON pl.id = pla.purchase_line_id
                UNION
                SELECT prla.warehouse_id, prl.product_id
                  FROM purchase_return_line_allocations prla
                  JOIN purchase_return_lines prl ON prl.id = prla.purchase_return_line_id
            )
            SELECT p.code AS product_code, p.name AS product_name,
                   c.name AS category_name, w.name AS warehouse_name,
                   COALESCE(ws.quantity, 0) AS stock,
                   COALESCE(ws.minimum_stock, 0) AS minimum_stock,
                   GREATEST(COALESCE(pc.manufacturing, 0) - COALESCE(rc.manufacturing, 0), 0) AS manufacturing,
                   GREATEST(COALESCE(pc.sent, 0) - COALESCE(rc.sent, 0), 0) AS sent,
                   GREATEST(COALESCE(pc.receiving, 0) - COALESCE(rc.receiving, 0), 0) AS receiving,
                   GREATEST(COALESCE(pc.confirmed, 0) - COALESCE(rc.confirmed, 0), 0) AS confirmed,
                   COALESCE(rc.returned, 0) AS returned
            FROM report_keys k
            JOIN products p ON p.id = k.product_id
            JOIN warehouses w ON w.id = k.warehouse_id
            LEFT JOIN categories c ON c.id = p.category_id
            LEFT JOIN warehouse_stock ws
                   ON ws.warehouse_id = k.warehouse_id
                  AND ws.product_id = k.product_id
            LEFT JOIN (
                SELECT pla.warehouse_id, pl.product_id,
                       SUM(CASE WHEN p.status = 'MANUFACTURING' THEN pla.quantity ELSE 0 END) AS manufacturing,
                       SUM(CASE WHEN p.status = 'SENT' THEN pla.quantity ELSE 0 END) AS sent,
                       SUM(CASE WHEN p.status = 'RECEIVING' THEN pla.quantity ELSE 0 END) AS receiving,
                       SUM(CASE WHEN p.status IN ('CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
                                THEN pla.quantity ELSE 0 END) AS confirmed
                  FROM purchase_line_allocations pla
                  JOIN purchase_lines pl ON pl.id = pla.purchase_line_id
                  JOIN purchases p ON p.id = pl.purchase_id
                 GROUP BY pla.warehouse_id, pl.product_id
            ) pc ON pc.warehouse_id = k.warehouse_id
                AND pc.product_id = k.product_id
            LEFT JOIN (
                SELECT prla.warehouse_id, prl.product_id,
                       SUM(CASE WHEN p.status = 'MANUFACTURING' THEN prla.allocated ELSE 0 END) AS manufacturing,
                       SUM(CASE WHEN p.status = 'SENT' THEN prla.allocated ELSE 0 END) AS sent,
                       SUM(CASE WHEN p.status = 'RECEIVING' THEN prla.allocated ELSE 0 END) AS receiving,
                       SUM(CASE WHEN p.status IN ('CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
                                THEN prla.allocated ELSE 0 END) AS confirmed,
                       SUM(prla.allocated) AS returned
                  FROM purchase_return_line_allocations prla
                  JOIN purchase_return_lines prl ON prl.id = prla.purchase_return_line_id
                  JOIN purchase_lines pl ON pl.id = prl.purchase_line_id
                  JOIN purchases p ON p.id = pl.purchase_id
                 GROUP BY prla.warehouse_id, prl.product_id
            ) rc ON rc.warehouse_id = k.warehouse_id
                AND rc.product_id = k.product_id
            WHERE 1 = 1
            """;

    private final NamedParameterJdbcTemplate jdbc;

    public JdbcPurchaseInventoryReportQueryAdapter(
            NamedParameterJdbcTemplate jdbc) {
        this.jdbc = jdbc;
    }

    @Override
    public PurchaseInventoryReportData find(
            PurchaseInventoryReportFilter filter) {
        MapSqlParameterSource parameters = new MapSqlParameterSource();
        StringBuilder sql = new StringBuilder(QUERY);
        if (!filter.warehouseIds().isEmpty()) {
            sql.append(" AND k.warehouse_id IN (:warehouseIds) ");
            parameters.addValue("warehouseIds",
                    filter.warehouseIds().stream().map(JdbcPurchaseInventoryReportQueryAdapter::bytes)
                            .toList());
        }
        if (!filter.categoryIds().isEmpty()) {
            sql.append(" AND p.category_id IN (:categoryIds) ");
            parameters.addValue("categoryIds",
                    filter.categoryIds().stream().map(JdbcPurchaseInventoryReportQueryAdapter::bytes)
                            .toList());
        }
        if (filter.search() != null && !filter.search().isEmpty()) {
            sql.append("""
                     AND (LOWER(p.name) LIKE :search ESCAPE '!'
                       OR LOWER(p.code) LIKE :search ESCAPE '!')
                    """);
            parameters.addValue("search",
                    "%" + filter.search().toLowerCase(Locale.ROOT)
                            .replace("!", "!!").replace("%", "!%")
                            .replace("_", "!_") + "%");
        }
        sql.append(" ORDER BY p.name ASC, p.code ASC, w.name ASC ");

        List<PurchaseInventoryReportRow> rows = jdbc.query(sql.toString(),
                parameters, (row, index) -> new PurchaseInventoryReportRow(
                        row.getString("product_code"),
                        row.getString("product_name"),
                        row.getString("category_name"),
                        row.getString("warehouse_name"),
                        value(row.getBigDecimal("stock")),
                        value(row.getBigDecimal("minimum_stock")),
                        value(row.getBigDecimal("manufacturing")),
                        value(row.getBigDecimal("sent")),
                        value(row.getBigDecimal("receiving")),
                        value(row.getBigDecimal("confirmed")),
                        value(row.getBigDecimal("returned"))));

        return new PurchaseInventoryReportData(rows, totals(rows));
    }

    private static PurchaseInventoryReportData.Totals totals(
            List<PurchaseInventoryReportRow> rows) {
        BigDecimal stock = BigDecimal.ZERO;
        BigDecimal minimumStock = BigDecimal.ZERO;
        BigDecimal manufacturing = BigDecimal.ZERO;
        BigDecimal sent = BigDecimal.ZERO;
        BigDecimal receiving = BigDecimal.ZERO;
        BigDecimal confirmed = BigDecimal.ZERO;
        BigDecimal returned = BigDecimal.ZERO;
        for (PurchaseInventoryReportRow row : rows) {
            stock = stock.add(row.stock());
            minimumStock = minimumStock.add(row.minimumStock());
            manufacturing = manufacturing.add(row.manufacturing());
            sent = sent.add(row.sent());
            receiving = receiving.add(row.receiving());
            confirmed = confirmed.add(row.confirmed());
            returned = returned.add(row.returned());
        }
        return new PurchaseInventoryReportData.Totals(stock, minimumStock,
                manufacturing, sent, receiving, confirmed, returned);
    }

    private static BigDecimal value(BigDecimal value) {
        return value != null ? value : BigDecimal.ZERO;
    }

    private static byte[] bytes(UUID id) {
        return ByteBuffer.allocate(Long.BYTES * 2)
                .putLong(id.getMostSignificantBits())
                .putLong(id.getLeastSignificantBits()).array();
    }
}
