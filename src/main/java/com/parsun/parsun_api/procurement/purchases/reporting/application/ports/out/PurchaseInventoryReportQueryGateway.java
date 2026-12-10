package com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;

public interface PurchaseInventoryReportQueryGateway {

    PurchaseInventoryReportData find(PurchaseInventoryReportFilter filter);
}
