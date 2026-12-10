package com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.services;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.use_case.GeneratePurchaseInventoryReportExcelUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportExcelPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportQueryGateway;

public class GeneratePurchaseInventoryReportExcelUseCaseImpl
        implements
            GeneratePurchaseInventoryReportExcelUseCase {

    private final PurchaseInventoryReportQueryGateway query;
    private final PurchaseInventoryReportExcelPort excel;

    public GeneratePurchaseInventoryReportExcelUseCaseImpl(
            PurchaseInventoryReportQueryGateway query,
            PurchaseInventoryReportExcelPort excel) {
        this.query = query;
        this.excel = excel;
    }

    @Override
    public byte[] execute(PurchaseInventoryReportFilter filter) {
        return excel.generateExcel(query.find(filter));
    }
}
