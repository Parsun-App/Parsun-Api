package com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;

public interface PurchaseInventoryReportPdfPort {

    byte[] generatePdf(PurchaseInventoryReportData data);
}
