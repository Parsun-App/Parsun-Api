package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.pdf;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportDetailLine;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportPdfPort;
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
import java.util.Map;

public class SalesReportPdfGenerator implements SalesReportPdfPort {

    private final PdfBranding branding;
    private final CompanyFeatureFlags flags;

    public SalesReportPdfGenerator(PdfBranding branding) {
        this(branding, CompanyFeatureFlags.allEnabled());
    }

    public SalesReportPdfGenerator(PdfBranding branding,
            CompanyFeatureFlags flags) {
        this.branding = branding;
        this.flags = flags != null ? flags : CompanyFeatureFlags.allEnabled();
    }

    @Override
    public byte[] generatePdf(SalesReportData data) {
        boolean detailed = "DETAILED".equals(data.mode());
        boolean unitsEnabled = flags.unitsEnabled();
        Map<String, List<SalesReportDetailLine>> detailsByGroup = data
                .detailsByGroup();
        return FastTablePdfRenderer.render(branding, PageSize.A4.rotate(),
                ReportMessages.text("sales.invoices.reports.salesReport"),
                subtitle(data), columns(detailed),
                rows(data, detailed, unitsEnabled, detailsByGroup),
                trailingLines(data, detailed),
                ReportMessages.text("sales.invoices.reports.page"),
                ReportMessages.text("sales.invoices.reports.of"));
    }

    private static List<FastTablePdfRenderer.Column> columns(
            boolean detailed) {
        List<FastTablePdfRenderer.Column> columns = new ArrayList<>();
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.customer"), 4f,
                TextAlignment.LEFT));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.invoiceCount"), 1f,
                TextAlignment.CENTER));
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.quantitySold"), 1.3f,
                TextAlignment.RIGHT));
        if (detailed) {
            columns.add(new FastTablePdfRenderer.Column(
                    ReportMessages.text("sales.invoices.reports.returnedQuantity"),
                    1.3f, TextAlignment.RIGHT));
        }
        columns.add(new FastTablePdfRenderer.Column(
                ReportMessages.text("sales.invoices.reports.totalLabel"), 1.6f,
                TextAlignment.RIGHT));
        if (detailed) {
            columns.add(new FastTablePdfRenderer.Column(
                    ReportMessages.text("sales.invoices.reports.returns"), 1.4f,
                    TextAlignment.RIGHT));
            columns.add(new FastTablePdfRenderer.Column(
                    ReportMessages.text("sales.invoices.reports.netTotal"), 1.6f,
                    TextAlignment.RIGHT));
        }
        return columns;
    }

    private List<String[]> rows(SalesReportData data,
            boolean detailed, boolean unitsEnabled,
            Map<String, List<SalesReportDetailLine>> detailsByGroup) {
        List<String[]> rows = new ArrayList<>();
        for (SalesReportRow row : data.rows()) {
            List<SalesReportDetailLine> details = detailsByGroup
                    .getOrDefault(row.groupKey(), List.of());
            BigDecimal returnedQuantity = details.stream()
                    .map(SalesReportDetailLine::returnedQuantity)
                    .reduce(BigDecimal.ZERO, BigDecimal::add);
            rows.add(groupValues(row, returnedQuantity, detailed));
            if (detailed) {
                for (SalesReportDetailLine detail : details) {
                    rows.add(detailValues(detail, unitsEnabled));
                }
            }
        }
        return rows;
    }

    private static String[] groupValues(SalesReportRow row,
            BigDecimal returnedQuantity, boolean detailed) {
        if (detailed) {
            return new String[]{row.groupLabel(),
                    String.valueOf(row.invoiceCount()), number(row.quantity()),
                    number(returnedQuantity), money(row.grossTotal()),
                    money(row.returns()), money(row.netTotal())};
        }
        return new String[]{row.groupLabel(),
                String.valueOf(row.invoiceCount()), number(row.quantity()),
                money(row.grossTotal())};
    }

    private String[] detailValues(SalesReportDetailLine detail,
            boolean unitsEnabled) {
        String label = detail.code() == null || detail.code().isBlank()
                ? detail.label()
                : detail.code() + " · " + detail.label();
        return new String[]{"    • " + label,
                String.valueOf(detail.invoiceCount()),
                QuantityFormatter.format(detail.quantity(),
                        detail.baseUnit(), unitsEnabled),
                QuantityFormatter.format(detail.returnedQuantity(),
                        detail.baseUnit(), unitsEnabled),
                money(detail.grossTotal()), money(detail.returns()),
                money(detail.netTotal())};
    }

    private static List<String> trailingLines(SalesReportData data,
            boolean detailed) {
        SalesReportData.Totals totals = data.totals();
        List<String> lines = new ArrayList<>();
        lines.add(ReportMessages.text("sales.invoices.reports.totalQuantity")
                + number(totals.quantity()));
        if (detailed) {
            lines.add(ReportMessages.text(
                    "sales.invoices.reports.totalReturnedQuantity")
                    + number(totals.returnedQuantity()));
        }
        lines.add(ReportMessages.text("sales.invoices.reports.totalLabel") + ": $"
                + money(totals.grossTotal()));
        if (detailed) {
            lines.add(ReportMessages.text("sales.invoices.reports.returns")
                    + ": $" + money(totals.returns()));
            lines.add(ReportMessages.text("sales.invoices.reports.netTotal")
                    + ": $" + money(totals.netTotal()));
        }
        return lines;
    }

    private static String subtitle(SalesReportData data) {
        String mode = "DETAILED".equals(data.mode())
                ? ReportMessages.text("sales.invoices.reports.detailed")
                : ReportMessages.text("sales.invoices.reports.simple");
        String period = data.from() == null
                ? ReportMessages.text("sales.invoices.reports.allDates")
                : data.from() + ReportMessages.text("sales.invoices.reports.to")
                        + data.to();
        return ReportMessages.text("sales.invoices.reports.generatedOn")
                + data.generatedAt()
                        .format(ReportMessages.dateTimeFormatter())
                + ReportMessages.text("sales.invoices.reports.period") + period
                + ReportMessages.text("sales.invoices.reports.mode") + mode;
    }

    private static String number(BigDecimal value) {
        return String.format(ReportMessages.locale(), "%.2f", value);
    }

    private static String money(BigDecimal value) {
        return String.format(ReportMessages.locale(), "%.2f", value);
    }
}
