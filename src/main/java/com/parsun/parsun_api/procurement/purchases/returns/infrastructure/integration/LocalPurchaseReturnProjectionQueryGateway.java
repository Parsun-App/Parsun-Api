package com.parsun.parsun_api.procurement.purchases.returns.infrastructure.integration;

import com.parsun.parsun_api.inventory.warehouses.management.application.ports.in.WarehouseDirectoryQuery;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnProjectionQueryGateway;
import org.springframework.stereotype.Component;

import java.util.Optional;
import java.util.UUID;

@Component
public class LocalPurchaseReturnProjectionQueryGateway
        implements
            PurchaseReturnProjectionQueryGateway {

    private final PurchaseRepository purchases;
    private final WarehouseDirectoryQuery warehouses;

    public LocalPurchaseReturnProjectionQueryGateway(
            PurchaseRepository purchases, WarehouseDirectoryQuery warehouses) {
        this.purchases = purchases;
        this.warehouses = warehouses;
    }

    @Override
    public Optional<PurchaseLabels> findPurchase(UUID purchaseId) {
        return purchases.findById(PurchaseId.of(purchaseId))
                .map(purchase -> new PurchaseLabels(
                        purchase.getPurchaseNumber().value(),
                        purchase.getSupplierName(), purchase.getSupplierRif()));
    }

    @Override
    public Optional<String> findWarehouseName(UUID warehouseId) {
        return warehouses.findById(warehouseId).map(warehouse -> warehouse.name());
    }
}
