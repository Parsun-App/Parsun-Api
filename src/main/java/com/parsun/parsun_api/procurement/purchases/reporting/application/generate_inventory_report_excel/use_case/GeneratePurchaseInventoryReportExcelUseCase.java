package com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.use_case;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;

public interface GeneratePurchaseInventoryReportExcelUseCase {

    byte[] execute(PurchaseInventoryReportFilter filter);
}
