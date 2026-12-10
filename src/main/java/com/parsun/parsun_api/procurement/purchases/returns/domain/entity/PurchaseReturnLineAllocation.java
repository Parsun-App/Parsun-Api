package com.parsun.parsun_api.procurement.purchases.returns.domain.entity;

import java.math.BigDecimal;
import java.util.UUID;

public class PurchaseReturnLineAllocation {

    private final UUID id;
    private final UUID warehouseId;
    private final BigDecimal allocated;

    private PurchaseReturnLineAllocation(UUID id, UUID warehouseId,
            BigDecimal allocated) {
        this.id = id;
        this.warehouseId = warehouseId;
        this.allocated = allocated;
    }

    public static PurchaseReturnLineAllocation create(UUID warehouseId,
            BigDecimal allocated) {
        return new PurchaseReturnLineAllocation(UUID.randomUUID(), warehouseId,
                allocated);
    }

    public static PurchaseReturnLineAllocation reconstitute(UUID id,
            UUID warehouseId, BigDecimal allocated) {
        return new PurchaseReturnLineAllocation(id, warehouseId, allocated);
    }

    public UUID getId() {
        return id;
    }
    public UUID getWarehouseId() {
        return warehouseId;
    }
    public BigDecimal getAllocated() {
        return allocated;
    }
}
