package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.pdf;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportPdfPort;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
import com.parsun.parsun_api.shared.infrastructure.format.QuantityFormatter;
import com.parsun.parsun_api.shared.infrastructure.pdf.FastTablePdfRenderer;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.itextpdf.kernel.geom.PageSize;
import com.itextpdf.layout.properties.TextAlignment;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;

public class TopProductsReportPdfGenerator
        implements
            TopProductsReportPdfPort {

    private final PdfBranding branding;
    private final CompanyFeatureFlags flags;

    public TopProductsReportPdfGenerator(PdfBranding branding) {
        this(branding, CompanyFeatureFlags.allEnabled());
    }

    public TopProductsReportPdfGenerator(PdfBranding branding,
            CompanyFeatureFlags flags) {
        this.branding = branding;
        this.flags = flags != null ? flags : CompanyFeatureFlags.allEnabled();
    }

    @Override
    public byte[] generatePdf(TopProductReportData data) {
        boolean unitsEnabled = flags.unitsEnabled();
        return FastTablePdfRenderer.render(branding, PageSize.A4.rotate(),
                ReportMessages.text(
                        "sales.invoices.reports.topProductsReport"),
                subtitle(data), columns(), rows(data, unitsEnabled),
                trailingLines(data),
                ReportMessages.text("sales.invoices.reports.page"),
                ReportMessages.text("sales.invoices.reports.of"));
    }

    private static List<FastTablePdfRenderer.Column> columns() {
        List<FastTablePdfRenderer.Column> columns = new ArrayList<>();
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.rank"), 0.6f,
                TextAlignment.CENTER));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.productLabel"), 4f,
                TextAlignment.LEFT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.invoiceCount"), 0.9f,
                TextAlignment.CENTER));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.stock"), 1f,
                TextAlignment.RIGHT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.quantitySold"), 1.2f,
                TextAlignment.RIGHT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.returnedQuantity"),
                1f, TextAlignment.RIGHT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.totalLabel"), 1.4f,
                TextAlignment.RIGHT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.returns"), 1.3f,
                TextAlignment.RIGHT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.netTotal"), 1.5f,
                TextAlignment.RIGHT));
        return columns;
    }

    private List<String[]> rows(TopProductReportData data,
            boolean unitsEnabled) {
        return data.rows().stream()
                .map(row -> values(row, unitsEnabled)).toList();
    }

    private String[] values(TopProductReportRow row, boolean unitsEnabled) {
        String label = row.code() == null || row.code().isBlank()
                ? row.name()
                : row.code() + " · " + row.name();
        return new String[]{String.valueOf(row.rank()), label,
                String.valueOf(row.invoiceCount()),
                QuantityFormatter.format(row.stockQuantity(), row.baseUnit(),
                        unitsEnabled),
                QuantityFormatter.format(row.quantity(), row.baseUnit(),
                        unitsEnabled),
                QuantityFormatter.format(row.returnedQuantity(),
                        row.baseUnit(), unitsEnabled),
                money(row.grossTotal()),
                money(row.returns()), money(row.netTotal())};
    }

    private static List<String> trailingLines(TopProductReportData data) {
        TopProductReportData.Totals totals = data.totals();
        List<String> lines = new ArrayList<>();
        lines.add(ReportMessages.text("sales.invoices.reports.totalProducts")
                + totals.products());
        lines.add(ReportMessages.text("sales.invoices.reports.totalQuantity")
                + number(totals.quantity()));
        lines.add(ReportMessages.text(
                "sales.invoices.reports.totalReturnedQuantity")
                + number(totals.returnedQuantity()));
        lines.add(ReportMessages.text("sales.invoices.reports.totalLabel") + ": $"
                + money(totals.grossTotal()));
        lines.add(ReportMessages.text("sales.invoices.reports.returns") + ": $"
                + money(totals.returns()));
        lines.add(ReportMessages.text("sales.invoices.reports.netTotal") + ": $"
                + money(totals.netTotal()));
        return lines;
    }

    private static String subtitle(TopProductReportData data) {
        String period = data.from() == null
                ? ReportMessages.text("sales.invoices.reports.allDates")
                : data.from() + ReportMessages.text("sales.invoices.reports.to")
                        + data.to();
        String limit = data.limit() == null
                ? ReportMessages.text("sales.invoices.reports.allProductsLimit")
                : String.valueOf(data.limit());
        return ReportMessages.text("sales.invoices.reports.generatedOn")
                + data.generatedAt()
                        .format(ReportMessages.dateTimeFormatter())
                + ReportMessages.text("sales.invoices.reports.period") + period
                + ReportMessages.text("sales.invoices.reports.limitLabel")
                + limit;
    }

    private static String number(BigDecimal value) {
        return String.format(ReportMessages.locale(), "%.2f", value);
    }

    private static String money(BigDecimal value) {
        return String.format(ReportMessages.locale(), "%.2f", value);
    }
}
