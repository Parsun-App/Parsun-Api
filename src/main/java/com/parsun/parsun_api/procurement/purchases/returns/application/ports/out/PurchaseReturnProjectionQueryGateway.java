package com.parsun.parsun_api.procurement.purchases.returns.application.ports.out;

import java.util.Optional;
import java.util.UUID;

public interface PurchaseReturnProjectionQueryGateway {

    Optional<PurchaseLabels> findPurchase(UUID purchaseId);

    Optional<String> findWarehouseName(UUID warehouseId);

    record PurchaseLabels(String number, String supplierName,
            String supplierRif) {
    }
}
