package com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.use_case;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;

public interface GeneratePurchaseInventoryReportPdfUseCase {

    byte[] execute(PurchaseInventoryReportFilter filter);
}
