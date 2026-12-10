package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.web;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.use_case.GeneratePurchaseInventoryReportExcelUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.use_case.GeneratePurchaseInventoryReportPdfUseCase;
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
@RequestMapping("/api/reports/purchases/inventory")
public class PurchaseInventoryReportController {

    private final GeneratePurchaseInventoryReportPdfUseCase pdfUseCase;
    private final GeneratePurchaseInventoryReportExcelUseCase excelUseCase;

    public PurchaseInventoryReportController(
            GeneratePurchaseInventoryReportPdfUseCase pdfUseCase,
            GeneratePurchaseInventoryReportExcelUseCase excelUseCase) {
        this.pdfUseCase = pdfUseCase;
        this.excelUseCase = excelUseCase;
    }

    @GetMapping("/pdf")
    @PreAuthorize("hasAuthority('PURCHASES_REPORT_PDF')")
    public ResponseEntity<byte[]> getPdf(
            @RequestParam(required = false) List<UUID> warehouseId,
            @RequestParam(required = false) List<UUID> categoryId,
            @RequestParam(required = false) String search) {
        byte[] pdf = pdfUseCase.execute(
                new PurchaseInventoryReportFilter(warehouseId, categoryId,
                        search));
        return file(pdf, "application/pdf",
                "reporte-inventario-compras-" + LocalDate.now() + ".pdf");
    }

    @GetMapping("/excel")
    @PreAuthorize("hasAuthority('PURCHASES_REPORT_PDF')")
    public ResponseEntity<byte[]> getExcel(
            @RequestParam(required = false) List<UUID> warehouseId,
            @RequestParam(required = false) List<UUID> categoryId,
            @RequestParam(required = false) String search) {
        byte[] excel = excelUseCase.execute(
                new PurchaseInventoryReportFilter(warehouseId, categoryId,
                        search));
        return file(excel,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                "reporte-inventario-compras-" + LocalDate.now() + ".xlsx");
    }

    private static ResponseEntity<byte[]> file(byte[] content,
            String contentType, String filename) {
        return ResponseEntity.ok().contentType(MediaType.parseMediaType(contentType))
                .header(HttpHeaders.CONTENT_DISPOSITION,
                        "attachment; filename=\"" + filename + "\"")
                .body(content);
    }
}
