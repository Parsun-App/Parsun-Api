package com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.pdf;

import com.parsun.parsun_api.inventory.warehouses.reporting.application.dto.response.MovementReportResponse;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.MovementsPdfPort;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
import com.parsun.parsun_api.shared.infrastructure.pdf.FastTablePdfRenderer;
import com.parsun.parsun_api.shared.infrastructure.pdf.FastTablePdfRenderer.Column;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.parsun.parsun_api.shared.infrastructure.format.QuantityFormatter;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.itextpdf.layout.properties.TextAlignment;

import java.time.LocalDate;
import java.time.format.DateTimeFormatter;
import java.util.List;

public class MovementsPdfGenerator implements MovementsPdfPort {

    private final PdfBranding branding;
    private final CompanyFeatureFlags flags;

    public MovementsPdfGenerator() {
        this(new PdfBranding());
    }

    public MovementsPdfGenerator(PdfBranding branding) {
        this(branding, CompanyFeatureFlags.allEnabled());
    }

    public MovementsPdfGenerator(PdfBranding branding, CompanyFeatureFlags flags) {
        this.branding = branding;
        this.flags = flags != null ? flags : CompanyFeatureFlags.allEnabled();
    }

    @Override
    public byte[] generatePdf(List<MovementReportResponse> items) {
        boolean unitsEnabled = flags.unitsEnabled();
        DateTimeFormatter dtf = ReportMessages.dateTimeFormatter();
        List<Column> columns = List.of(
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.date"), 2f,
                        TextAlignment.CENTER),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.warehouse"), 2.5f,
                        TextAlignment.LEFT),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.product"), 3f,
                        TextAlignment.LEFT),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.sku"), 1.5f,
                        TextAlignment.CENTER),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.type"), 2f,
                        TextAlignment.CENTER),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.quantity"), 1.2f,
                        TextAlignment.RIGHT),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.previousStock"), 1.5f,
                        TextAlignment.RIGHT),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.newStock"), 1.5f,
                        TextAlignment.RIGHT),
                new Column(ReportMessages
                        .text("inventory.warehouses.reports.notes"), 3f,
                        TextAlignment.LEFT));
        List<String[]> rows = items.stream()
                .map(item -> new String[]{
                        item.createdAt() != null
                                ? item.createdAt().format(dtf)
                                : "-",
                        item.warehouseName(), item.productName(), item.sku(),
                        ReportMessages.code(item.movementType()),
                        QuantityFormatter.format(item.quantity(),
                                item.baseUnit(), unitsEnabled),
                        QuantityFormatter.format(item.previousStock(),
                                item.baseUnit(), unitsEnabled),
                        QuantityFormatter.format(item.newStock(),
                                item.baseUnit(), unitsEnabled),
                        item.notes() != null ? item.notes() : "-"})
                .toList();
        String subtitle = ReportMessages
                .text("inventory.warehouses.reports.generatedOn")
                + LocalDate.now().format(ReportMessages.dateFormatter());
        return FastTablePdfRenderer.render(branding, com.itextpdf.kernel.geom.PageSize.A4.rotate(),
                ReportMessages.text(
                        "inventory.warehouses.reports.stockMovementHistory"),
                subtitle, columns, rows, List.of(),
                ReportMessages.text("inventory.warehouses.reports.page"),
                ReportMessages.text("inventory.warehouses.reports.of"));
    }

    private static String formatQuantity(java.math.BigDecimal value) {
        return value != null ? value.stripTrailingZeros().toPlainString() : "";
    }
}
