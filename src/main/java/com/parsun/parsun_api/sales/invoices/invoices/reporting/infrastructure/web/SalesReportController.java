package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.web;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_excel.use_case.GenerateSalesReportExcelUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.use_case.GenerateSalesReportPdfUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.use_case.GenerateTopProductsReportExcelUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_pdf.use_case.GenerateTopProductsReportPdfUseCase;
import org.springframework.format.annotation.DateTimeFormat;
import org.springframework.http.HttpHeaders;
import org.springframework.http.MediaType;
import org.springframework.http.ResponseEntity;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RestController;

import java.time.LocalDate;
import java.util.List;
import java.util.UUID;

@RestController
@RequestMapping("/api/reports/sales")
public class SalesReportController {

    private final GenerateSalesReportPdfUseCase generateSalesReportPdfUseCase;
    private final GenerateSalesReportExcelUseCase generateSalesReportExcelUseCase;
    private final GenerateTopProductsReportPdfUseCase generateTopProductsReportPdfUseCase;
    private final GenerateTopProductsReportExcelUseCase generateTopProductsReportExcelUseCase;

    public SalesReportController(
            GenerateSalesReportPdfUseCase generateSalesReportPdfUseCase,
            GenerateSalesReportExcelUseCase generateSalesReportExcelUseCase,
            GenerateTopProductsReportPdfUseCase generateTopProductsReportPdfUseCase,
            GenerateTopProductsReportExcelUseCase generateTopProductsReportExcelUseCase) {
        this.generateSalesReportPdfUseCase = generateSalesReportPdfUseCase;
        this.generateSalesReportExcelUseCase = generateSalesReportExcelUseCase;
        this.generateTopProductsReportPdfUseCase = generateTopProductsReportPdfUseCase;
        this.generateTopProductsReportExcelUseCase = generateTopProductsReportExcelUseCase;
    }

    @GetMapping("/pdf")
    @PreAuthorize("hasAuthority('SALES_INVOICES_INVOICES_REPORT_PDF')")
    public ResponseEntity<byte[]> getSalesReportPdf(
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateFrom,
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateTo,
            @RequestParam(required = false) List<UUID> customerIds,
            @RequestParam(defaultValue = "SIMPLE") String mode) {
        SalesReportFilter filter = new SalesReportFilter(dateFrom, dateTo,
                customerIds, mode);
        byte[] pdf = generateSalesReportPdfUseCase.execute(filter);
        String filename = "ventas-por-cliente-" + LocalDate.now() + ".pdf";
        return ResponseEntity.ok().contentType(MediaType.APPLICATION_PDF)
                .header(HttpHeaders.CONTENT_DISPOSITION,
                        "attachment; filename=\"" + filename + "\"")
                .body(pdf);
    }

    @GetMapping("/excel")
    @PreAuthorize("hasAuthority('SALES_INVOICES_INVOICES_REPORT_PDF')")
    public ResponseEntity<byte[]> getSalesReportExcel(
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateFrom,
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateTo,
            @RequestParam(required = false) List<UUID> customerIds,
            @RequestParam(defaultValue = "SIMPLE") String mode) {
        SalesReportFilter filter = new SalesReportFilter(dateFrom, dateTo,
                customerIds, mode);
        byte[] excel = generateSalesReportExcelUseCase.execute(filter);
        String filename = "ventas-por-cliente-" + LocalDate.now() + ".xlsx";
        return ResponseEntity.ok()
                .contentType(MediaType.APPLICATION_OCTET_STREAM)
                .header(HttpHeaders.CONTENT_DISPOSITION,
                        "attachment; filename=\"" + filename + "\"")
                .body(excel);
    }

    @GetMapping("/top-products/pdf")
    @PreAuthorize("hasAuthority('SALES_INVOICES_INVOICES_REPORT_PDF')")
    public ResponseEntity<byte[]> getTopProductsReportPdf(
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateFrom,
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateTo,
            @RequestParam(required = false) List<UUID> categoryIds,
            @RequestParam(required = false) Integer limit) {
        TopProductReportFilter filter = new TopProductReportFilter(dateFrom,
                dateTo, categoryIds, (limit == null || limit <= 0) ? 100 : limit);
        byte[] pdf = generateTopProductsReportPdfUseCase.execute(filter);
        String filename = "productos-mas-vendidos-" + LocalDate.now() + ".pdf";
        return ResponseEntity.ok().contentType(MediaType.APPLICATION_PDF)
                .header(HttpHeaders.CONTENT_DISPOSITION,
                        "attachment; filename=\"" + filename + "\"")
                .body(pdf);
    }

    @GetMapping("/top-products/excel")
    @PreAuthorize("hasAuthority('SALES_INVOICES_INVOICES_REPORT_PDF')")
    public ResponseEntity<byte[]> getTopProductsReportExcel(
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateFrom,
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateTo,
            @RequestParam(required = false) List<UUID> categoryIds,
            @RequestParam(required = false) Integer limit) {
        TopProductReportFilter filter = new TopProductReportFilter(dateFrom,
                dateTo, categoryIds, (limit == null || limit <= 0) ? 100 : limit);
        byte[] excel = generateTopProductsReportExcelUseCase.execute(filter);
        String filename = "productos-mas-vendidos-" + LocalDate.now() + ".xlsx";
        return ResponseEntity.ok()
                .contentType(MediaType.APPLICATION_OCTET_STREAM)
                .header(HttpHeaders.CONTENT_DISPOSITION,
                        "attachment; filename=\"" + filename + "\"")
                .body(excel);
    }
}
