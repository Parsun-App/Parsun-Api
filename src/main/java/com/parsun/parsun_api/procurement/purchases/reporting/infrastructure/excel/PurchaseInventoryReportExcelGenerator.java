package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.excel;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportGroup;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportRow;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportExcelPort;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;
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

public class PurchaseInventoryReportExcelGenerator
        implements
            PurchaseInventoryReportExcelPort {

    private static final int COLUMNS = 8;

    @Override
    public byte[] generateExcel(PurchaseInventoryReportData data) {
        SXSSFWorkbook workbook = new SXSSFWorkbook();
        try (ByteArrayOutputStream output = new ByteArrayOutputStream()) {
            Sheet sheet = workbook.createSheet(ReportMessages
                    .text("procurement.purchases.reports.invReportTitle"));

            CellStyle titleStyle = titleStyle(workbook);
            CellStyle subtitleStyle = subtitleStyle(workbook);
            CellStyle productStyle = productStyle(workbook);
            CellStyle headerStyle = headerStyle(workbook);
            CellStyle cellStyle = cellStyle(workbook);
            CellStyle totalStyle = totalStyle(workbook);

            Row titleRow = sheet.createRow(0);
            Cell titleCell = titleRow.createCell(0);
            titleCell.setCellValue(ReportMessages
                    .text("procurement.purchases.reports.invReportTitle"));
            titleCell.setCellStyle(titleStyle);
            sheet.addMergedRegion(new CellRangeAddress(0, 0, 0,
                    COLUMNS - 1));

            Row subtitleRow = sheet.createRow(1);
            Cell subtitleCell = subtitleRow.createCell(0);
            subtitleCell.setCellValue(ReportMessages
                    .text("procurement.purchases.reports.generatedOn")
                    + LocalDate.now().format(ReportMessages.dateFormatter())
                    + " | "
                    + ReportMessages.text(
                            "procurement.purchases.reports.invProductsLabel")
                    + data.groups().size());
            subtitleCell.setCellStyle(subtitleStyle);
            sheet.addMergedRegion(new CellRangeAddress(1, 1, 0,
                    COLUMNS - 1));

            int rowIndex = 3;
            for (PurchaseInventoryReportGroup group : data.groups()) {
                Row productRow = sheet.createRow(rowIndex++);
                Cell productCell = productRow.createCell(0);
                productCell.setCellValue(productLabel(group));
                productCell.setCellStyle(productStyle);
                for (int i = 1; i < COLUMNS; i++) {
                    productRow.createCell(i).setCellStyle(productStyle);
                }

                Row headerRow = sheet.createRow(rowIndex++);
                for (int i = 0; i < COLUMNS; i++) {
                    Cell cell = headerRow.createCell(i);
                    cell.setCellValue(headers()[i]);
                    cell.setCellStyle(headerStyle);
                }

                for (PurchaseInventoryReportRow item : group.warehouses()) {
                    Row row = sheet.createRow(rowIndex++);
                    stringCell(row, 0, item.warehouseName(), cellStyle);
                    numberCell(row, 1, item.stock(), cellStyle);
                    numberCell(row, 2, item.minimumStock(), cellStyle);
                    numberCell(row, 3, item.manufacturing(), cellStyle);
                    numberCell(row, 4, item.sent(), cellStyle);
                    numberCell(row, 5, item.receiving(), cellStyle);
                    numberCell(row, 6, item.confirmed(), cellStyle);
                    numberCell(row, 7, item.returned(), cellStyle);
                }

                Row totalRow = sheet.createRow(rowIndex++);
                stringCell(totalRow, 0,
                        ReportMessages.text(
                                "procurement.purchases.reports.invTotal"),
                        totalStyle);
                numberCell(totalRow, 1, group.stock(), totalStyle);
                numberCell(totalRow, 2, group.minimumStock(), totalStyle);
                numberCell(totalRow, 3, group.manufacturing(), totalStyle);
                numberCell(totalRow, 4, group.sent(), totalStyle);
                numberCell(totalRow, 5, group.receiving(), totalStyle);
                numberCell(totalRow, 6, group.confirmed(), totalStyle);
                numberCell(totalRow, 7, group.returned(), totalStyle);

                rowIndex++;
            }

            sheet.setColumnWidth(0, 9000);
            for (int i = 1; i < COLUMNS; i++) {
                sheet.setColumnWidth(i, 4200);
            }

            workbook.write(output);
            return output.toByteArray();
        } catch (IOException exception) {
            throw new RuntimeException(
                    "Error generating purchase inventory Excel", exception);
        } finally {
            workbook.dispose();
        }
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
                ReportMessages.text(
                        "procurement.purchases.reports.invSent"),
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
            return label + "  (" + group.categoryName() + ")";
        }
        return label;
    }

    private static CellStyle titleStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 16);
        style.setFont(font);
        return style;
    }

    private static CellStyle subtitleStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setFontHeightInPoints((short) 9);
        font.setColor(IndexedColors.GREY_50_PERCENT.getIndex());
        style.setFont(font);
        return style;
    }

    private static CellStyle productStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 11);
        style.setFont(font);
        style.setFillForegroundColor(IndexedColors.GREY_25_PERCENT.getIndex());
        style.setFillPattern(FillPatternType.SOLID_FOREGROUND);
        style.setVerticalAlignment(VerticalAlignment.CENTER);
        return style;
    }

    private static CellStyle headerStyle(SXSSFWorkbook workbook) {
        CellStyle style = workbook.createCellStyle();
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 9);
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
        font.setFontHeightInPoints((short) 9);
        style.setFont(font);
        style.setVerticalAlignment(VerticalAlignment.CENTER);
        border(style);
        return style;
    }

    private static CellStyle totalStyle(SXSSFWorkbook workbook) {
        CellStyle style = cellStyle(workbook);
        Font font = workbook.createFont();
        font.setBold(true);
        font.setFontHeightInPoints((short) 9);
        style.setFont(font);
        style.setFillForegroundColor(IndexedColors.GREY_25_PERCENT.getIndex());
        style.setFillPattern(FillPatternType.SOLID_FOREGROUND);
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

    private static void numberCell(Row row, int column, BigDecimal value,
            CellStyle style) {
        Cell cell = row.createCell(column);
        cell.setCellValue(value == null ? 0d : value.doubleValue());
        cell.setCellStyle(style);
    }
}
