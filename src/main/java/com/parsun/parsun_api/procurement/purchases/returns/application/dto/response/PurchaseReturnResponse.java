package com.parsun.parsun_api.procurement.purchases.returns.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.List;
import java.util.UUID;

public record PurchaseReturnResponse(UUID id, String returnNumber,
        UUID purchaseId, String purchaseNumber, UUID supplierId,
        String supplierName, String supplierRif, String returnType,
        String reason, BigDecimal total, UUID createdBy, String createdByName,
        LocalDateTime createdAt, LocalDateTime updatedAt,
        List<ReturnLineResponse> lines) {

    public record ReturnLineResponse(UUID purchaseLineId, UUID productId,
            BigDecimal quantity, BigDecimal unitCost, BigDecimal subtotal,
            List<AllocationResponse> allocations) {
        public record AllocationResponse(UUID warehouseId, String warehouseName,
                BigDecimal allocated) {
        }
    }
}
