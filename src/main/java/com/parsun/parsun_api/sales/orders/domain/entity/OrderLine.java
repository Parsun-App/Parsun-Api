package com.parsun.parsun_api.sales.orders.domain.entity;

import java.math.BigDecimal;
import java.util.List;
import java.util.Objects;
import java.util.UUID;

import com.parsun.parsun_api.sales.orders.domain.valueobjects.OrderLineId;

public class OrderLine {

    private final OrderLineId id;
    private final UUID productId;
    private final String productName;
    private final String productCode;
    private final UUID categoryId;
    private final BigDecimal quantity;
    private final BigDecimal unitPrice;
    private final BigDecimal lineTotal;
    private final boolean sellByLot;
    private final String lotType;
    private final Integer unitsPerLot;
    private final BigDecimal baseQuantity;
    private final List<OrderLineAllocation> allocations;

    private OrderLine(OrderLineId id, UUID productId, String productName,
            String productCode, UUID categoryId, BigDecimal quantity,
            BigDecimal unitPrice, boolean sellByLot, String lotType,
            Integer unitsPerLot, BigDecimal baseQuantity,
            List<OrderLineAllocation> allocations) {
        Objects.requireNonNull(id, "OrderLine id cannot be null");
        Objects.requireNonNull(productId, "Product id cannot be null");
        Objects.requireNonNull(productName, "Product name cannot be null");
        Objects.requireNonNull(productCode, "Product code cannot be null");
        Objects.requireNonNull(quantity, "Quantity cannot be null");
        Objects.requireNonNull(unitPrice, "Unit price cannot be null");

        if (quantity.compareTo(BigDecimal.ZERO) <= 0) {
            throw new IllegalArgumentException(
                    "Quantity must be greater than zero");
        }
        if (unitPrice.compareTo(BigDecimal.ZERO) < 0) {
            throw new IllegalArgumentException(
                    "Unit price must be greater than or equal to zero");
        }

        this.id = id;
        this.productId = productId;
        this.productName = productName;
        this.productCode = productCode;
        this.categoryId = categoryId;
        this.quantity = quantity;
        this.unitPrice = unitPrice;
        this.lineTotal = quantity.multiply(unitPrice);
        this.sellByLot = sellByLot;
        this.lotType = lotType;
        this.unitsPerLot = unitsPerLot;
        this.baseQuantity = baseQuantity != null ? baseQuantity : quantity;
        this.allocations = allocations != null
                ? new java.util.ArrayList<>(allocations)
                : new java.util.ArrayList<>();
    }

    public static OrderLine create(UUID productId, String productName,
            String productCode, BigDecimal quantity, BigDecimal unitPrice,
            List<OrderLineAllocation> allocations) {
        return create(productId, productName, productCode, null, quantity,
                unitPrice, allocations);
    }

    public static OrderLine create(UUID productId, String productName,
            String productCode, UUID categoryId, BigDecimal quantity,
            BigDecimal unitPrice, List<OrderLineAllocation> allocations) {
        return create(productId, productName, productCode, categoryId,
                quantity, unitPrice, false, null, null, quantity, allocations);
    }

    public static OrderLine create(UUID productId, String productName,
            String productCode, UUID categoryId, BigDecimal quantity,
            BigDecimal unitPrice, boolean sellByLot, String lotType,
            Integer unitsPerLot, BigDecimal baseQuantity,
            List<OrderLineAllocation> allocations) {
        return new OrderLine(OrderLineId.generate(), productId, productName,
                productCode, categoryId, quantity, unitPrice, sellByLot,
                lotType, unitsPerLot, baseQuantity, allocations);
    }

    public static OrderLine reconstitute(OrderLineId id, UUID productId,
            String productName, String productCode, BigDecimal quantity,
            BigDecimal unitPrice, List<OrderLineAllocation> allocations) {
        return reconstitute(id, productId, productName, productCode, null,
                quantity, unitPrice, allocations);
    }

    public static OrderLine reconstitute(OrderLineId id, UUID productId,
            String productName, String productCode, UUID categoryId,
            BigDecimal quantity, BigDecimal unitPrice,
            List<OrderLineAllocation> allocations) {
        return new OrderLine(id, productId, productName, productCode,
                categoryId, quantity, unitPrice, false, null, null, quantity,
                allocations);
    }

    public static OrderLine reconstitute(OrderLineId id, UUID productId,
            String productName, String productCode, UUID categoryId,
            BigDecimal quantity, BigDecimal unitPrice, boolean sellByLot,
            String lotType, Integer unitsPerLot, BigDecimal baseQuantity,
            List<OrderLineAllocation> allocations) {
        return new OrderLine(id, productId, productName, productCode,
                categoryId, quantity, unitPrice, sellByLot, lotType,
                unitsPerLot, baseQuantity, allocations);
    }

    public OrderLineId getId() {
        return id;
    }
    public UUID getProductId() {
        return productId;
    }
    public String getProductName() {
        return productName;
    }
    public String getProductCode() {
        return productCode;
    }
    public UUID getCategoryId() {
        return categoryId;
    }
    public BigDecimal getQuantity() {
        return quantity;
    }
    public BigDecimal getUnitPrice() {
        return unitPrice;
    }
    public BigDecimal getLineTotal() {
        return lineTotal;
    }
    public boolean isSellByLot() {
        return sellByLot;
    }
    public String getLotType() {
        return lotType;
    }
    public Integer getUnitsPerLot() {
        return unitsPerLot;
    }
    public BigDecimal getBaseQuantity() {
        return baseQuantity;
    }
    public List<OrderLineAllocation> getAllocations() {
        return allocations;
    }

    public void addAllocation(OrderLineAllocation allocation) {
        allocations.add(allocation);
    }
}
