package com.parsun.parsun_api.procurement.purchases.returns.domain.entity;

import java.math.BigDecimal;
import java.util.List;
import java.util.Objects;
import java.util.UUID;

public class PurchaseReturnLine {

    private final UUID purchaseLineId;
    private final UUID productId;
    private final BigDecimal quantity;
    private final BigDecimal unitCost;
    private final BigDecimal subtotal;
    private final List<PurchaseReturnLineAllocation> allocations;

    private PurchaseReturnLine(UUID purchaseLineId, UUID productId,
            BigDecimal quantity, BigDecimal unitCost, BigDecimal subtotal,
            List<PurchaseReturnLineAllocation> allocations) {
        Objects.requireNonNull(purchaseLineId,
                "Purchase line id cannot be null");
        Objects.requireNonNull(productId, "Product id cannot be null");
        Objects.requireNonNull(quantity, "Quantity cannot be null");
        Objects.requireNonNull(unitCost, "Unit cost cannot be null");
        Objects.requireNonNull(subtotal, "Subtotal cannot be null");

        if (quantity.compareTo(BigDecimal.ZERO) <= 0) {
            throw new IllegalArgumentException(
                    "Quantity must be greater than zero");
        }
        if (unitCost.compareTo(BigDecimal.ZERO) < 0) {
            throw new IllegalArgumentException(
                    "Unit cost must be greater than or equal to zero");
        }

        this.purchaseLineId = purchaseLineId;
        this.productId = productId;
        this.quantity = quantity;
        this.unitCost = unitCost;
        this.subtotal = subtotal;
        this.allocations = allocations != null
                ? List.copyOf(allocations)
                : List.of();
    }

    public static PurchaseReturnLine create(UUID purchaseLineId, UUID productId,
            BigDecimal quantity, BigDecimal unitCost, BigDecimal subtotal,
            List<PurchaseReturnLineAllocation> allocations) {
        return new PurchaseReturnLine(purchaseLineId, productId, quantity,
                unitCost, subtotal, allocations);
    }

    public BigDecimal allocatedTotal() {
        return allocations.stream()
                .map(PurchaseReturnLineAllocation::getAllocated)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
    }

    public UUID getPurchaseLineId() {
        return purchaseLineId;
    }
    public UUID getProductId() {
        return productId;
    }
    public BigDecimal getQuantity() {
        return quantity;
    }
    public BigDecimal getUnitCost() {
        return unitCost;
    }
    public BigDecimal getSubtotal() {
        return subtotal;
    }
    public List<PurchaseReturnLineAllocation> getAllocations() {
        return allocations;
    }
}
