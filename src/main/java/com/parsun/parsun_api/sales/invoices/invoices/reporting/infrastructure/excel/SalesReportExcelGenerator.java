package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.excel;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportDetailLine;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportRow;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportExcelPort;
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
import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

public class SalesReportExcelGenerator implements SalesReportExcelPort {

    private final CompanyFeatureFlags flags;

    public SalesReportExcelGenerator() {
        this(CompanyFeatureFlags.allEnabled());
    }

    public SalesReportExcelGenerator(CompanyFeatureFlags flags) {
        this.flags = flags != null ? flags : CompanyFeatureFlags.allEnabled();
    }

    @Override
    public byte[] generateExcel(SalesReportData data) {
        boolean detailed = "DETAILED".equals(data.mode());
        String[] headers = headers(detailed);

        SXSSFWorkbook workbook = new SXSSFWorkbook();
        try (ByteArrayOutputStream output = new ByteArrayOutputStream()) {
            Sheet sheet = workbook.createSheet(
                    ReportMessages.text("sales.invoices.reports.salesReport"));

            CellStyle headerStyle = headerStyle(workbook);
            CellStyle cellStyle = cellStyle(workbook);
            CellStyle groupStyle = groupStyle(workbook);
            CellStyle moneyStyle = moneyStyle(workbook);
            CellStyle totalStyle = totalStyle(workbook);

            Row titleRow = sheet.createRow(0);
            Cell titleCell = titleRow.createCell(0);
            titleCell.setCellValue(
                    ReportMessages.text("sales.invoices.reports.salesReport"));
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
            Map<String, List<SalesReportDetailLine>> detailsByGroup = data
                    .detailsByGroup();
            for (SalesReportRow item : data.rows()) {
                List<SalesReportDetailLine> details = detailsByGroup
                        .getOrDefault(item.groupKey(), List.of());
                BigDecimal returnedQuantity = details.stream()
                        .map(SalesReportDetailLine::returnedQuantity)
                        .reduce(BigDecimal.ZERO, BigDecimal::add);
                Row groupRow = sheet.createRow(rowIndex++);
                fillGroupRow(groupRow, item, returnedQuantity, detailed,
                        groupStyle, moneyStyle);
                if (detailed) {
                    for (SalesReportDetailLine detail : details) {
                        Row detailRow = sheet.createRow(rowIndex++);
                        fillDetailRow(detailRow, detail, cellStyle, moneyStyle,
                                unitsEnabled);
                    }
                }
            }

            Row totalsRow = sheet.createRow(rowIndex);
            fillTotals(totalsRow, data.totals(), detailed, totalStyle,
                    moneyStyle);

            for (int i = 0; i < headers.length; i++) {
                sheet.setColumnWidth(i, i == 0 ? 11000 : 4200);
            }

            workbook.write(output);
            return output.toByteArray();
        } catch (IOException exception) {
            throw new RuntimeException("Error generating sales Excel",
                    exception);
        } finally {
            workbook.dispose();
        }
    }

    private static String[] headers(boolean detailed) {
        List<String> headers = new ArrayList<>();
        headers.add(ReportMessages.text("sales.invoices.reports.customer"));
        headers.add(ReportMessages.text("sales.invoices.reports.invoiceCount"));
        headers.add(ReportMessages.text("sales.invoices.reports.quantitySold"));
        if (detailed) {
            headers.add(ReportMessages.text(
                    "sales.invoices.reports.returnedQuantity"));
        }
        headers.add(ReportMessages.text("sales.invoices.reports.totalLabel"));
        if (detailed) {
            headers.add(ReportMessages.text("sales.invoices.reports.returns"));
            headers.add(ReportMessages.text("sales.invoices.reports.netTotal"));
        }
        return headers.toArray(String[]::new);
    }

    private static void fillGroupRow(Row row, SalesReportRow item,
            BigDecimal returnedQuantity, boolean detailed, CellStyle textStyle,
            CellStyle moneyStyle) {
        stringCell(row, 0, item.groupLabel(), textStyle);
        numericCell(row, 1, item.invoiceCount(), textStyle);
        numericCell(row, 2, item.quantity().doubleValue(), textStyle);
        int column = 3;
        if (detailed) {
            numericCell(row, column++, returnedQuantity.doubleValue(),
                    textStyle);
        }
        moneyCell(row, column++, item.grossTotal().doubleValue(), moneyStyle);
        if (detailed) {
            moneyCell(row, column++, item.returns().doubleValue(), moneyStyle);
            moneyCell(row, column, item.netTotal().doubleValue(), moneyStyle);
        }
    }

    private void fillDetailRow(Row row, SalesReportDetailLine detail,
            CellStyle textStyle, CellStyle moneyStyle, boolean unitsEnabled) {
        String label = detail.code() == null || detail.code().isBlank()
                ? detail.label()
                : detail.code() + " · " + detail.label();
        stringCell(row, 0, "    • " + label, textStyle);
        numericCell(row, 1, detail.invoiceCount(), textStyle);
        stringCell(row, 2,
                QuantityFormatter.format(detail.quantity(),
                        detail.baseUnit(), unitsEnabled),
                textStyle);
        stringCell(row, 3,
                QuantityFormatter.format(detail.returnedQuantity(),
                        detail.baseUnit(), unitsEnabled),
                textStyle);
        moneyCell(row, 4, detail.grossTotal().doubleValue(), moneyStyle);
        moneyCell(row, 5, detail.returns().doubleValue(), moneyStyle);
        moneyCell(row, 6, detail.netTotal().doubleValue(), moneyStyle);
    }

    private static void fillTotals(Row row, SalesReportData.Totals totals,
            boolean detailed, CellStyle totalStyle, CellStyle moneyStyle) {
        stringCell(row, 0,
                ReportMessages.text("sales.invoices.reports.totalLabel"),
                totalStyle);
        numericCell(row, 1, totals.groups(), totalStyle);
        numericCell(row, 2, totals.quantity().doubleValue(), totalStyle);
        int column = 3;
        if (detailed) {
            numericCell(row, column++, totals.returnedQuantity().doubleValue(),
                    totalStyle);
        }
        moneyCell(row, column++, totals.grossTotal().doubleValue(), moneyStyle);
        if (detailed) {
            moneyCell(row, column++, totals.returns().doubleValue(),
                    moneyStyle);
            moneyCell(row, column, totals.netTotal().doubleValue(), moneyStyle);
        }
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
                + LocalDate.now().format(ReportMessages.dateFormatter())
                + ReportMessages.text("sales.invoices.reports.period") + period
                + ReportMessages.text("sales.invoices.reports.mode") + mode;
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

    private static CellStyle groupStyle(SXSSFWorkbook workbook) {
        CellStyle style = cellStyle(workbook);
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 10);
        style.setFont(font);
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
