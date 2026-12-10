package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.excel;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportExcelPort;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
import com.parsun.parsun_api.shared.infrastructure.format.QuantityFormatter;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import org.apache.poi.ss.usermodel.BorderStyle;
import org.apache.poi.ss.usermodel.Cell;
import org.apache.poi.ss.usermodel.CellStyle;
import org.apache.poi.ss.usermodel.FillPatternType;
import org.apache.poi.ss.usermodel.Font;
import org.apache.poi.ss.usermodel.HorizontalAlignment;
import org.apache.poi.ss.usermodel.IndexedColors;
import org.apache.poi.ss.usermodel.Row;
import org.apache.poi.ss.usermodel.Sheet;
import org.apache.poi.ss.usermodel.VerticalAlignment;
import org.apache.poi.ss.util.CellRangeAddress;
import org.apache.poi.xssf.streaming.SXSSFWorkbook;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.time.LocalDate;

public class TopProductsReportExcelGenerator
        implements
            TopProductsReportExcelPort {

    private final CompanyFeatureFlags flags;

    public TopProductsReportExcelGenerator() {
        this(CompanyFeatureFlags.allEnabled());
    }

    public TopProductsReportExcelGenerator(CompanyFeatureFlags flags) {
        this.flags = flags != null ? flags : CompanyFeatureFlags.allEnabled();
    }

    @Override
    public byte[] generateExcel(TopProductReportData data) {
        String[] headers = headers();

        SXSSFWorkbook workbook = new SXSSFWorkbook();
        try (ByteArrayOutputStream output = new ByteArrayOutputStream()) {
            Sheet sheet = workbook.createSheet(ReportMessages
                    .text("sales.invoices.reports.topProductsReport"));

            CellStyle headerStyle = headerStyle(workbook);
            CellStyle cellStyle = cellStyle(workbook);
            CellStyle moneyStyle = moneyStyle(workbook);
            CellStyle totalStyle = totalStyle(workbook);

            Row titleRow = sheet.createRow(0);
            Cell titleCell = titleRow.createCell(0);
            titleCell.setCellValue(ReportMessages
                    .text("sales.invoices.reports.topProductsReport"));
            titleCell.setCellStyle(titleStyle(workbook));
            sheet.addMergedRegion(new CellRangeAddress(0, 0, 0,
                    headers.length - 1));

            sheet.createRow(1).createCell(0).setCellValue(subtitle(data));

            Row headerRow = sheet.createRow(3);
            for (int i = 0; i < headers.length; i++) {
                Cell cell = headerRow.createCell(i);
                cell.setCellValue(headers[i]);
                cell.setCellStyle(headerStyle);
            }

            int rowIndex = 4;
            boolean unitsEnabled = flags.unitsEnabled();
            for (TopProductReportRow item : data.rows()) {
                Row row = sheet.createRow(rowIndex++);
                String label = item.code() == null || item.code().isBlank()
                        ? item.name()
                        : item.code() + " · " + item.name();
                numericCell(row, 0, item.rank(), cellStyle);
                stringCell(row, 1, label, cellStyle);
                numericCell(row, 2, item.invoiceCount(), cellStyle);
                stringCell(row, 3,
                        QuantityFormatter.format(item.stockQuantity(),
                                item.baseUnit(), unitsEnabled),
                        cellStyle);
                stringCell(row, 4,
                        QuantityFormatter.format(item.quantity(),
                                item.baseUnit(), unitsEnabled),
                        cellStyle);
                stringCell(row, 5,
                        QuantityFormatter.format(item.returnedQuantity(),
                                item.baseUnit(), unitsEnabled),
                        cellStyle);
                moneyCell(row, 6, item.grossTotal().doubleValue(), moneyStyle);
                moneyCell(row, 7, item.returns().doubleValue(), moneyStyle);
                moneyCell(row, 8, item.netTotal().doubleValue(), moneyStyle);
            }

            Row totalsRow = sheet.createRow(rowIndex);
            fillTotals(totalsRow, data.totals(), totalStyle, moneyStyle);

            for (int i = 0; i < headers.length; i++) {
                sheet.setColumnWidth(i, i == 1 ? 11000 : 4200);
            }

            workbook.write(output);
            return output.toByteArray();
        } catch (IOException exception) {
            throw new RuntimeException(
                    "Error generating top products Excel", exception);
        } finally {
            workbook.dispose();
        }
    }

    private static String[] headers() {
        return new String[]{
                ReportMessages.text("sales.invoices.reports.rank"),
                ReportMessages.text("sales.invoices.reports.productLabel"),
                ReportMessages.text("sales.invoices.reports.invoiceCount"),
                ReportMessages.text("sales.invoices.reports.stock"),
                ReportMessages.text("sales.invoices.reports.quantitySold"),
                ReportMessages.text(
                        "sales.invoices.reports.returnedQuantity"),
                ReportMessages.text("sales.invoices.reports.totalLabel"),
                ReportMessages.text("sales.invoices.reports.returns"),
                ReportMessages.text("sales.invoices.reports.netTotal")};
    }

    private static void fillTotals(Row row, TopProductReportData.Totals totals,
            CellStyle totalStyle, CellStyle moneyStyle) {
        stringCell(row, 0, "", totalStyle);
        stringCell(row, 1,
                ReportMessages.text("sales.invoices.reports.totalLabel"),
                totalStyle);
        numericCell(row, 2, totals.products(), totalStyle);
        stringCell(row, 3, "", totalStyle);
        numericCell(row, 4, totals.quantity().doubleValue(), totalStyle);
        numericCell(row, 5, totals.returnedQuantity().doubleValue(),
                totalStyle);
        moneyCell(row, 6, totals.grossTotal().doubleValue(), moneyStyle);
        moneyCell(row, 7, totals.returns().doubleValue(), moneyStyle);
        moneyCell(row, 8, totals.netTotal().doubleValue(), moneyStyle);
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
                + LocalDate.now().format(ReportMessages.dateFormatter())
                + ReportMessages.text("sales.invoices.reports.period") + period
                + ReportMessages.text("sales.invoices.reports.limitLabel")
                + limit;
    }

    private static CellStyle titleStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 16);
        style.setFont(font);
        return style;
    }

    private static CellStyle headerStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 10);
        font.setColor(IndexedColors.WHITE.getIndex());
        style.setFont(font);
        style.setFillForegroundColor(IndexedColors.BLACK.getIndex());
        style.setFillPattern(FillPatternType.SOLID_FOREGROUND);
        style.setAlignment(HorizontalAlignment.CENTER);
        style.setVerticalAlignment(VerticalAlignment.CENTER);
        border(style);
        return style;
    }

    private static CellStyle cellStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setFontHeightInPoints((short) 10);
        style.setFont(font);
        style.setVerticalAlignment(VerticalAlignment.CENTER);
        border(style);
        return style;
    }

    private static CellStyle moneyStyle(SXSSFWorkbook workbook) {
        CellStyle style = cellStyle(workbook);
        style.setDataFormat(workbook.createDataFormat().getFormat("#,##0.00"));
        style.setAlignment(HorizontalAlignment.RIGHT);
        return style;
    }

    private static CellStyle totalStyle(SXSSFWorkbook workbook) {
        CellStyle style = cellStyle(workbook);
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 10);
        style.setFont(font);
        return style;
    }

    private static void border(CellStyle style) {
        style.setBorderBottom(BorderStyle.THIN);
        style.setBorderTop(BorderStyle.THIN);
        style.setBorderLeft(BorderStyle.THIN);
        style.setBorderRight(BorderStyle.THIN);
    }

    private static void stringCell(Row row, int column, String value,
            CellStyle style) {
        Cell cell = row.createCell(column);
        cell.setCellValue(value == null ? "" : value);
        cell.setCellStyle(style);
    }

    private static void numericCell(Row row, int column, Number value,
            CellStyle style) {
        Cell cell = row.createCell(column);
        cell.setCellValue(value == null ? 0d : value.doubleValue());
        cell.setCellStyle(style);
    }

    private static void moneyCell(Row row, int column, Number value,
            CellStyle style) {
        numericCell(row, column, value, style);
    }
}
