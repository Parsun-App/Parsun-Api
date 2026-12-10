package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.pdf;

import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
import com.itextpdf.kernel.colors.ColorConstants;
import com.itextpdf.kernel.colors.DeviceRgb;
import com.itextpdf.kernel.events.Event;
import com.itextpdf.kernel.events.IEventHandler;
import com.itextpdf.kernel.events.PdfDocumentEvent;
import com.itextpdf.kernel.font.PdfFont;
import com.itextpdf.kernel.font.PdfFontFactory;
import com.itextpdf.kernel.geom.PageSize;
import com.itextpdf.kernel.pdf.PdfDocument;
import com.itextpdf.kernel.pdf.PdfPage;
import com.itextpdf.kernel.pdf.PdfWriter;
import com.itextpdf.kernel.pdf.canvas.PdfCanvas;
import com.itextpdf.layout.Canvas;
import com.itextpdf.layout.Document;
import com.itextpdf.layout.borders.Border;
import com.itextpdf.layout.borders.SolidBorder;
import com.itextpdf.layout.element.Cell;
import com.itextpdf.layout.element.Paragraph;
import com.itextpdf.layout.element.Table;
import com.itextpdf.layout.properties.TextAlignment;
import com.itextpdf.layout.properties.UnitValue;
import com.itextpdf.layout.properties.VerticalAlignment;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.InvoiceReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.InvoicePdfPort;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.math.BigDecimal;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

public class InvoicePdfGenerator implements InvoicePdfPort {

    private final PdfBranding branding;
    private final com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags flags;

    public InvoicePdfGenerator() {
        this(new PdfBranding());
    }

    public InvoicePdfGenerator(PdfBranding branding) {
        this(branding,
                com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags
                        .allEnabled());
    }

    public InvoicePdfGenerator(PdfBranding branding,
            com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags flags) {
        this.branding = branding;
        this.flags = flags != null
                ? flags
                : com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags
                        .allEnabled();
    }

    private static final DeviceRgb LIGHT_GRAY_ROW = new DeviceRgb(245, 245,
            245);
    private static final DeviceRgb HEADER_BG = new DeviceRgb(30, 30, 30);
    private static final DeviceRgb HEADER_TEXT = new DeviceRgb(255, 255, 255);
    private static final DeviceRgb COLOR_GREEN = new DeviceRgb(34, 139, 34);
    private static final DeviceRgb COLOR_RED = new DeviceRgb(220, 20, 60);
    private static final DeviceRgb BORDER_COLOR = new DeviceRgb(200, 200, 200);

    @Override
    public byte[] generatePdf(InvoiceReportData invoice) {
        ByteArrayOutputStream baos = new ByteArrayOutputStream();
        try {
            PdfWriter writer = new PdfWriter(baos);
            PdfDocument pdfDoc = new PdfDocument(writer);
            pdfDoc.setDefaultPageSize(PageSize.A4);

            Document document = new Document(pdfDoc);
            document.setMargins(40, 40, 50, 40);

            PdfFont bold = PdfFontFactory.createFont(
                    com.itextpdf.io.font.constants.StandardFonts.HELVETICA_BOLD);
            PdfFont regular = PdfFontFactory.createFont(
                    com.itextpdf.io.font.constants.StandardFonts.HELVETICA);

            pdfDoc.addEventHandler(PdfDocumentEvent.END_PAGE,
                    new PageFooterHandler(regular));

            document.add(buildHeader(invoice, bold, regular));
            document.add(buildSectionTitle(
                    ReportMessages.text(
                            "sales.invoices.reports.customerDetails"),
                    bold));
            document.add(buildClientTable(invoice, bold, regular));
            document.add(buildSectionTitle(
                    ReportMessages.text(
                            "sales.invoices.reports.noteDetails"),
                    bold));
            boolean sellByLotEnabled = flags.sellByLotEnabled();
            document.add(buildLinesTable(invoice, bold, regular, sellByLotEnabled));
            document.add(buildTotalsTable(invoice, bold, regular));

            if (invoice.notes() != null && !invoice.notes().isEmpty()) {
                document.add(buildSectionTitle(
                        ReportMessages
                                .text("sales.invoices.reports.notes"),
                        bold));
                document.add(new Paragraph(invoice.notes()).setFont(regular)
                        .setFontSize(10)
                        .setFontColor(ColorConstants.DARK_GRAY));
            }

            if (invoice.status().equals("CANCELLED")
                    && invoice.cancelledReason() != null) {
                document.add(buildSectionTitle(ReportMessages.text(
                        "sales.invoices.reports.cancellationReason"),
                        bold));
                document.add(new Paragraph(invoice.cancelledReason())
                        .setFont(regular).setFontSize(10)
                        .setFontColor(COLOR_RED));
            }

            document.close();
        } catch (IOException e) {
            throw new RuntimeException("Error generating invoice PDF", e);
        }
        return baos.toByteArray();
    }

    private Table buildHeader(InvoiceReportData invoice, PdfFont bold,
            PdfFont regular) {
        Table header = new Table(
                UnitValue.createPercentArray(new float[]{50f, 50f}))
                .useAllAvailableWidth();
        header.setMarginBottom(20);

        Cell logoCell = new Cell().add(branding.logo())
                .setBorder(Border.NO_BORDER)
                .setVerticalAlignment(VerticalAlignment.MIDDLE);
        header.addCell(logoCell);

        String invoiceDate = invoice.createdAt()
                .format(ReportMessages.dateTimeFormatter());
        Cell infoCell = new Cell()
                .add(new Paragraph(ReportMessages
                        .text("sales.invoices.reports.noteNo")
                        + invoice.invoiceNumber()).setFont(bold).setFontSize(11)
                        .setTextAlignment(TextAlignment.RIGHT)
                        .setMarginBottom(2))
                .add(new Paragraph(ReportMessages
                        .text("sales.invoices.reports.dateLabel")
                        + invoiceDate).setFont(regular).setFontSize(10)
                        .setTextAlignment(TextAlignment.RIGHT)
                        .setFontColor(ColorConstants.DARK_GRAY))
                .setBorder(Border.NO_BORDER)
                .setVerticalAlignment(VerticalAlignment.MIDDLE);

        if (invoice.orderNumber() != null) {
            infoCell.add(new Paragraph(ReportMessages
                    .text("sales.invoices.reports.orderNo")
                    + invoice.orderNumber()).setFont(regular).setFontSize(10)
                    .setTextAlignment(TextAlignment.RIGHT)
                    .setFontColor(ColorConstants.DARK_GRAY));
        }

        header.addCell(infoCell);

        return header;
    }

    private Paragraph buildSectionTitle(String title, PdfFont bold) {
        return new Paragraph(title).setFont(bold).setFontSize(11)
                .setMarginTop(16).setMarginBottom(6)
                .setBorderBottom(new SolidBorder(BORDER_COLOR, 1));
    }

    private Table buildClientTable(InvoiceReportData invoice, PdfFont bold,
            PdfFont regular) {
        Table table = new Table(
                UnitValue.createPercentArray(new float[]{50f, 50f}))
                .useAllAvailableWidth();
        table.setMarginBottom(8);

        table.addCell(buildClientCell(
                ReportMessages
                        .text("sales.invoices.reports.customerLabel"),
                invoice.customerName(), bold, regular, true));
        table.addCell(buildClientCell(
                ReportMessages.text("sales.invoices.reports.taxId"),
                invoice.customerRif() != null ? invoice.customerRif() : "-",
                bold, regular, false));

        return table;
    }

    private Cell buildClientCell(String label, String value, PdfFont bold,
            PdfFont regular, boolean leftBorder) {
        Paragraph p = new Paragraph()
                .add(new com.itextpdf.layout.element.Text(label).setFont(bold)
                        .setFontSize(10))
                .add(new com.itextpdf.layout.element.Text(value)
                        .setFont(regular).setFontSize(10));

        Cell cell = new Cell().add(p).setBackgroundColor(LIGHT_GRAY_ROW)
                .setPadding(8).setBorder(new SolidBorder(BORDER_COLOR, 1));

        return cell;
    }

    private Table buildLinesTable(InvoiceReportData invoice, PdfFont bold,
            PdfFont regular, boolean sellByLotEnabled) {
        float[] columnWidths = {2f, 4f, 2f, 2f, 2f};
        Table table = new Table(UnitValue.createPercentArray(columnWidths))
                .useAllAvailableWidth();
        table.setMarginBottom(8);

        String[] headers = {
                ReportMessages.text("sales.invoices.reports.code"),
                ReportMessages
                        .text("sales.invoices.reports.description"),
                ReportMessages
                        .text("sales.invoices.reports.quantity"),
                ReportMessages
                        .text("sales.invoices.reports.unitPrice"),
                ReportMessages
                        .text("sales.invoices.reports.totalLabel")};
        for (String h : headers) {
            table.addHeaderCell(new Cell()
                    .add(new Paragraph(h).setFont(bold).setFontSize(9)
                            .setFontColor(HEADER_TEXT))
                    .setBackgroundColor(HEADER_BG)
                    .setTextAlignment(TextAlignment.CENTER).setPadding(6)
                    .setBorder(Border.NO_BORDER));
        }

        for (int i = 0; i < invoice.lines().size(); i++) {
            var line = invoice.lines().get(i);
            DeviceRgb rowBg = (i % 2 != 0) ? LIGHT_GRAY_ROW : null;

            addTableCell(table,
                    line.productCode() != null ? line.productCode() : "-",
                    regular, rowBg, TextAlignment.CENTER);
            addTableCell(table, describe(line, sellByLotEnabled), regular, rowBg,
                    TextAlignment.LEFT);
            addTableCell(table, quantity(line, sellByLotEnabled), regular, rowBg,
                    TextAlignment.CENTER);
            addTableCell(table, "$ " + formatDecimal(line.unitPrice()), regular,
                    rowBg, TextAlignment.RIGHT);
            addTableCell(table, "$ " + formatDecimal(line.lineTotal()), regular,
                    rowBg, TextAlignment.RIGHT);
        }

        return table;
    }

    private Table buildTotalsTable(InvoiceReportData invoice, PdfFont bold,
            PdfFont regular) {
        float[] widths = {70f, 30f};
        Table table = new Table(UnitValue.createPercentArray(widths));
        table.setHorizontalAlignment(
                com.itextpdf.layout.properties.HorizontalAlignment.RIGHT);
        table.setWidth(UnitValue.createPercentValue(45));
        table.setMarginTop(8);
        table.setBorder(new SolidBorder(BORDER_COLOR, 1));

        addTotalsRow(table,
                ReportMessages
                        .text("sales.invoices.reports.subtotal"),
                "$ " + formatDecimal(invoice.subtotal()), bold, regular, null);
        addTotalsRow(table,
                ReportMessages
                        .text("sales.invoices.reports.paymentMethod"),
                invoice.paymentType() != null
                        ? formatPaymentType(invoice.paymentType())
                        : "-",
                bold, regular, null);
        addTotalsRow(table,
                ReportMessages
                        .text("sales.invoices.reports.totalLabelAlt"),
                "$ " + formatDecimal(invoice.total()), bold, regular,
                COLOR_GREEN);

        return table;
    }

    private void addTotalsRow(Table table, String label, String value,
            PdfFont bold, PdfFont regular, DeviceRgb valueColor) {
        table.addCell(new Cell()
                .add(new Paragraph(label).setFont(bold).setFontSize(9))
                .setPadding(6).setBorder(Border.NO_BORDER));

        Paragraph valueParagraph = new Paragraph(value).setFont(bold)
                .setFontSize(9).setTextAlignment(TextAlignment.RIGHT);
        if (valueColor != null) {
            valueParagraph.setFontColor(valueColor);
        }
        table.addCell(new Cell().add(valueParagraph).setPadding(6)
                .setBorder(Border.NO_BORDER)
                .setTextAlignment(TextAlignment.RIGHT));
    }

    private static String formatPaymentType(String paymentType) {
        if (paymentType == null)
            return "-";
        return switch (paymentType.toUpperCase()) {
            case "CASH" ->
                ReportMessages.text("sales.invoices.reports.cash");
            case "CREDIT" ->
                ReportMessages.text("sales.invoices.reports.credit");
            default -> paymentType;
        };
    }

    private static String formatDecimal(BigDecimal value) {
        return String.format(ReportMessages.locale(), "%.2f", value);
    }

    private void addTableCell(Table table, String text, PdfFont font,
            DeviceRgb bg, TextAlignment align) {
        Cell cell = new Cell()
                .add(new Paragraph(text != null ? text : "").setFont(font)
                        .setFontSize(9))
                .setTextAlignment(align).setPaddingTop(5).setPaddingBottom(5)
                .setPaddingLeft(6).setPaddingRight(6)
                .setBorder(Border.NO_BORDER);
        if (bg != null) {
            cell.setBackgroundColor(bg);
        }
        table.addCell(cell);
    }

    private String describe(com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.InvoiceReportData.Line line, boolean sellByLotEnabled) {
        if (!sellByLotEnabled || !line.sellByLot()) {
            return line.productName();
        }
        return line.productName() + " (" + lotLabel(line.lotType()) + " x "
                + line.unitsPerLot() + ")";
    }

    private String quantity(com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.InvoiceReportData.Line line, boolean sellByLotEnabled) {
        if (!sellByLotEnabled || !line.sellByLot()) {
            return formatDecimal(line.quantity());
        }
        return formatDecimal(line.quantity()) + " " + lotLabel(line.lotType())
                + " (" + formatDecimal(line.baseQuantity()) + " u)";
    }

    private static String lotLabel(String lotType) {
        return lotType != null ? lotType : "-";
    }

    private static class PageFooterHandler implements IEventHandler {

        private final PdfFont font;

        PageFooterHandler(PdfFont font) {
            this.font = font;
        }

        @Override
        public void handleEvent(Event event) {
            PdfDocumentEvent docEvent = (PdfDocumentEvent) event;
            PdfDocument pdfDoc = docEvent.getDocument();
            PdfPage page = docEvent.getPage();
            int pageNumber = pdfDoc.getPageNumber(page);
            int totalPages = pdfDoc.getNumberOfPages();

            PdfCanvas canvas = new PdfCanvas(page.newContentStreamAfter(),
                    page.getResources(), pdfDoc);
            com.itextpdf.kernel.geom.Rectangle pageSize = page.getPageSize();

            try (Canvas layoutCanvas = new Canvas(canvas, pageSize)) {
                layoutCanvas.showTextAligned(
                        new Paragraph(ReportMessages
                                .text("sales.invoices.reports.page")
                                + pageNumber
                                + ReportMessages.text(
                                        "sales.invoices.reports.of")
                                + totalPages).setFont(font).setFontSize(8)
                                .setFontColor(ColorConstants.GRAY),
                        pageSize.getWidth() / 2, 20, TextAlignment.CENTER);
            }
        }
    }
}
