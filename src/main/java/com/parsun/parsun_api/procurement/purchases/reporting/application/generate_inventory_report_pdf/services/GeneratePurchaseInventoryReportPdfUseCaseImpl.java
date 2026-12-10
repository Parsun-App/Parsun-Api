package com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.services;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.use_case.GeneratePurchaseInventoryReportPdfUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportPdfPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportQueryGateway;

public class GeneratePurchaseInventoryReportPdfUseCaseImpl
        implements
            GeneratePurchaseInventoryReportPdfUseCase {

    private final PurchaseInventoryReportQueryGateway query;
    private final PurchaseInventoryReportPdfPort pdf;

    public GeneratePurchaseInventoryReportPdfUseCaseImpl(
            PurchaseInventoryReportQueryGateway query,
            PurchaseInventoryReportPdfPort pdf) {
        this.query = query;
        this.pdf = pdf;
    }

    @Override
    public byte[] execute(PurchaseInventoryReportFilter filter) {
        return pdf.generatePdf(query.find(filter));
    }
}
