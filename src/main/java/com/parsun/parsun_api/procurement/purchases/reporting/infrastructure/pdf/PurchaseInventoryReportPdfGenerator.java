package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.pdf;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportGroup;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportRow;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportPdfPort;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.itextpdf.kernel.font.PdfFont;
import com.itextpdf.kernel.font.PdfFontFactory;
import com.itextpdf.kernel.geom.PageSize;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.List;

public class PurchaseInventoryReportPdfGenerator
        implements
            PurchaseInventoryReportPdfPort {

    private static final float[] WIDTHS = {28f, 10f, 10f, 9f, 8f, 9f, 10f,
            9f};

    private final PdfBranding branding;

    public PurchaseInventoryReportPdfGenerator() {
        this(new PdfBranding());
    }

    public PurchaseInventoryReportPdfGenerator(PdfBranding branding) {
        this.branding = branding;
    }

    @Override
    public byte[] generatePdf(PurchaseInventoryReportData data) {
        try {
            PdfFont bold = PdfFontFactory.createFont(
                    com.itextpdf.io.font.constants.StandardFonts.HELVETICA_BOLD);
            PdfFont regular = PdfFontFactory.createFont(
                    com.itextpdf.io.font.constants.StandardFonts.HELVETICA);

            String subtitle = ReportMessages
                    .text("procurement.purchases.reports.generatedOn")
                    + LocalDate.now().format(ReportMessages.dateFormatter())
                    + "   |   "
                    + ReportMessages.text(
                            "procurement.purchases.reports.invProductsLabel")
                    + data.groups().size();

            return PurchaseInventorySectionPdfRenderer.render(branding,
                    PageSize.A4.rotate(),
                    ReportMessages.text(
                            "procurement.purchases.reports.invReportTitle"),
                    subtitle, WIDTHS, buildLines(data),
                    ReportMessages.text("procurement.purchases.reports.page"),
                    ReportMessages.text("procurement.purchases.reports.of"),
                    bold, regular);
        } catch (java.io.IOException exception) {
            throw new RuntimeException(
                    "Error generating purchase inventory PDF", exception);
        }
    }

    private static List<PurchaseInventorySectionPdfRenderer.Line> buildLines(
            PurchaseInventoryReportData data) {
        List<PurchaseInventorySectionPdfRenderer.Line> lines = new ArrayList<>();
        String[] headers = headers();
        List<PurchaseInventoryReportGroup> groups = data.groups();
        for (int g = 0; g < groups.size(); g++) {
            PurchaseInventoryReportGroup group = groups.get(g);
            lines.add(PurchaseInventorySectionPdfRenderer.Line
                    .title(productLabel(group)));
            lines.add(PurchaseInventorySectionPdfRenderer.Line.header(headers));
            for (int i = 0; i < group.warehouses().size(); i++) {
                PurchaseInventoryReportRow row = group.warehouses().get(i);
                lines.add(PurchaseInventorySectionPdfRenderer.Line.data(
                        new String[]{row.warehouseName(), format(row.stock()),
                                format(row.minimumStock()),
                                format(row.manufacturing()),
                                format(row.sent()), format(row.receiving()),
                                format(row.confirmed()),
                                format(row.returned())},
                        i % 2 != 0));
            }
            lines.add(PurchaseInventorySectionPdfRenderer.Line.total(
                    new String[]{
                            ReportMessages.text(
                                    "procurement.purchases.reports.invTotal"),
                            format(group.stock()),
                            format(group.minimumStock()),
                            format(group.manufacturing()),
                            format(group.sent()),
                            format(group.receiving()),
                            format(group.confirmed()),
                            format(group.returned())}));
            if (g < groups.size() - 1) {
                lines.add(PurchaseInventorySectionPdfRenderer.Line.spacer());
            }
        }
        return lines;
    }

    private static String[] headers() {
        return new String[]{
                ReportMessages.text(
                        "procurement.purchases.reports.invWarehouse"),
                ReportMessages.text(
                        "procurement.purchases.reports.invStock"),
                ReportMessages.text(
                        "procurement.purchases.reports.invMinimum"),
                ReportMessages.text(
                        "procurement.purchases.reports.invManufacturing"),
                ReportMessages.text("procurement.purchases.reports.invSent"),
                ReportMessages.text(
                        "procurement.purchases.reports.invReceiving"),
                ReportMessages.text(
                        "procurement.purchases.reports.invConfirmed"),
                ReportMessages.text(
                        "procurement.purchases.reports.invReturned")};
    }

    private static String productLabel(PurchaseInventoryReportGroup group) {
        String label = group.productCode() == null
                || group.productCode().isBlank()
                        ? group.productName()
                        : group.productCode() + " · " + group.productName();
        if (group.categoryName() != null && !group.categoryName().isBlank()) {
            return label + "   (" + group.categoryName() + ")";
        }
        return label;
    }

    private static String format(BigDecimal value) {
        if (value == null) {
            return "0";
        }
        return value.stripTrailingZeros().toPlainString();
    }
}
