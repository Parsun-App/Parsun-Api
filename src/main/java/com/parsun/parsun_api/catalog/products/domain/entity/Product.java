package com.parsun.parsun_api.catalog.products.domain.entity;

import com.parsun.parsun_api.catalog.products.domain.valueobjects.LotType;
import com.parsun.parsun_api.catalog.products.domain.valueobjects.ProductPrice;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.UUID;

public class Product {

    private final UUID id;
    private String code;
    private String name;
    private String description;
    private UUID categoryId;
    private boolean composite;
    private final UnitOfMeasure baseUnit;
    private boolean sellByLot;
    private LotType lotType;
    private Integer unitsPerLot;
    private boolean active;
    private String photo;
    private BigDecimal purchasePrice;
    private BigDecimal taxRate;
    private List<ProductComponent> components;
    private List<ProductPrice> productPrices;
    private final LocalDateTime createdAt;
    private LocalDateTime updatedAt;

    private Product(UUID id, String code, String name, String description,
            UUID categoryId, boolean composite, UnitOfMeasure baseUnit,
            boolean sellByLot, LotType lotType, Integer unitsPerLot,
            boolean active, String photo, BigDecimal purchasePrice,
            BigDecimal taxRate, List<ProductComponent> components,
            List<ProductPrice> productPrices, LocalDateTime createdAt,
            LocalDateTime updatedAt) {
        validateCode(code);
        validateName(name);
        this.id = id;
        this.code = code.trim().toUpperCase();
        this.name = name.trim();
        this.description = description;
        this.categoryId = categoryId;
        this.composite = composite;
        this.baseUnit = baseUnit != null ? baseUnit : UnitOfMeasure.UNIT;
        validateLot(this.baseUnit, sellByLot, lotType, unitsPerLot);
        this.sellByLot = sellByLot;
        this.lotType = sellByLot ? lotType : null;
        this.unitsPerLot = sellByLot ? unitsPerLot : null;
        this.active = active;
        this.photo = photo;
        this.purchasePrice = purchasePrice;
        this.taxRate = taxRate == null ? BigDecimal.ZERO : taxRate;
        this.components = new ArrayList<>(
                components != null ? components : List.of());
        this.productPrices = new ArrayList<>(
                productPrices != null ? productPrices : List.of());
        this.createdAt = createdAt;
        this.updatedAt = updatedAt;
    }

    public static Product create(String code, String name, String description,
            UUID categoryId, boolean composite, BigDecimal purchasePrice) {
        return create(code, name, description, categoryId, composite,
                UnitOfMeasure.UNIT, false, null, null, purchasePrice,
                BigDecimal.ZERO);
    }

    public static Product create(String code, String name, String description,
            UUID categoryId, boolean composite, UnitOfMeasure baseUnit,
            boolean sellByLot, LotType lotType, Integer unitsPerLot,
            BigDecimal purchasePrice, BigDecimal taxRate) {
        LocalDateTime now = LocalDateTime.now();
        return new Product(null, code, name, description, categoryId, composite,
                baseUnit, sellByLot, lotType, unitsPerLot, true, null,
                purchasePrice, taxRate, List.of(), List.of(), now, now);
    }

    public static Product reconstitute(UUID id, String code, String name,
            String description, UUID categoryId, boolean composite,
            boolean active, String photo, BigDecimal purchasePrice,
            List<ProductComponent> components, List<ProductPrice> productPrices,
            LocalDateTime createdAt, LocalDateTime updatedAt) {
        return reconstitute(id, code, name, description, categoryId, composite,
                UnitOfMeasure.UNIT, false, null, null, active, photo,
                purchasePrice, BigDecimal.ZERO, components, productPrices,
                createdAt, updatedAt);
    }

    public static Product reconstitute(UUID id, String code, String name,
            String description, UUID categoryId, boolean composite,
            UnitOfMeasure baseUnit, boolean sellByLot, LotType lotType,
            Integer unitsPerLot, boolean active, String photo,
            BigDecimal purchasePrice, BigDecimal taxRate,
            List<ProductComponent> components, List<ProductPrice> productPrices,
            LocalDateTime createdAt, LocalDateTime updatedAt) {
        return new Product(id, code, name, description, categoryId, composite,
                baseUnit, sellByLot, lotType, unitsPerLot, active, photo,
                purchasePrice, taxRate, components, productPrices, createdAt,
                updatedAt);
    }

    public void update(String name, String description, UUID categoryId,
            BigDecimal purchasePrice, Boolean active) {
        update(name, description, categoryId, purchasePrice, this.taxRate,
                active);
    }

    public void update(String name, String description, UUID categoryId,
            BigDecimal purchasePrice, BigDecimal taxRate, Boolean active) {
        validateName(name);
        this.name = name.trim();
        this.description = description;
        this.categoryId = categoryId;
        this.purchasePrice = purchasePrice;
        this.taxRate = taxRate == null ? BigDecimal.ZERO : taxRate;
        if (active != null)
            this.active = active;
        this.updatedAt = LocalDateTime.now();
    }

    public void updateLot(Boolean sellByLot, LotType lotType,
            Integer unitsPerLot) {
        boolean effectiveSellByLot = Boolean.TRUE.equals(sellByLot);
        validateLot(this.baseUnit, effectiveSellByLot, lotType, unitsPerLot);
        this.sellByLot = effectiveSellByLot;
        this.lotType = effectiveSellByLot ? lotType : null;
        this.unitsPerLot = effectiveSellByLot ? unitsPerLot : null;
        this.updatedAt = LocalDateTime.now();
    }

    private static void validateLot(UnitOfMeasure baseUnit, boolean sellByLot,
            LotType lotType, Integer unitsPerLot) {
        if (!sellByLot) {
            return;
        }
        if (baseUnit != UnitOfMeasure.UNIT) {
            throw new IllegalArgumentException(
                    "Lots can only be sold for products measured in units");
        }
        if (lotType == null) {
            throw new IllegalArgumentException("Lot type is required");
        }
        if (unitsPerLot == null || unitsPerLot <= 0) {
            throw new IllegalArgumentException(
                    "Units per lot must be greater than zero");
        }
    }

    public void makeComposite() {
        this.composite = true;
        this.updatedAt = LocalDateTime.now();
    }

    public void activate() {
        this.active = true;
        this.updatedAt = LocalDateTime.now();
    }

    public void deactivate() {
        this.active = false;
        this.updatedAt = LocalDateTime.now();
    }

    public void setProductPrices(List<ProductPrice> productPrices) {
        this.productPrices = new ArrayList<>(
                productPrices != null ? productPrices : List.of());
        this.updatedAt = LocalDateTime.now();
    }

    public void setComponents(List<ProductComponent> components) {
        if (!this.composite) {
            throw new IllegalStateException(
                    "Cannot set components on a non-composite product");
        }
        this.components = new ArrayList<>(components);
        this.updatedAt = LocalDateTime.now();
    }

    public void assignPhoto(String photoPath) {
        this.photo = photoPath;
        this.updatedAt = LocalDateTime.now();
    }

    public void removePhoto() {
        this.photo = null;
        this.updatedAt = LocalDateTime.now();
    }

    private void validateCode(String code) {
        if (code == null || code.isBlank()) {
            throw new IllegalArgumentException(
                    "Product code cannot be null or blank");
        }
        if (code.trim().length() > 50) {
            throw new IllegalArgumentException(
                    "Product code cannot exceed 50 characters");
        }
    }

    private void validateName(String name) {
        if (name == null || name.isBlank()) {
            throw new IllegalArgumentException(
                    "Product name cannot be null or blank");
        }
        if (name.trim().length() > 200) {
            throw new IllegalArgumentException(
                    "Product name cannot exceed 200 characters");
        }
    }

    public UUID getId() {
        return id;
    }
    public String getCode() {
        return code;
    }
    public String getName() {
        return name;
    }
    public String getDescription() {
        return description;
    }
    public UUID getCategoryId() {
        return categoryId;
    }
    public boolean isComposite() {
        return composite;
    }
    public UnitOfMeasure getBaseUnit() {
        return baseUnit;
    }
    public boolean isSellByLot() {
        return sellByLot;
    }
    public LotType getLotType() {
        return lotType;
    }
    public Integer getUnitsPerLot() {
        return unitsPerLot;
    }
    public boolean isActive() {
        return active;
    }
    public String getPhoto() {
        return photo;
    }
    public BigDecimal getPurchasePrice() {
        return purchasePrice;
    }
    public BigDecimal getTaxRate() {
        return taxRate;
    }
    public List<ProductComponent> getComponents() {
        return Collections.unmodifiableList(components);
    }
    public List<ProductPrice> getProductPrices() {
        return Collections.unmodifiableList(productPrices);
    }
    public LocalDateTime getCreatedAt() {
        return createdAt;
    }
    public LocalDateTime getUpdatedAt() {
        return updatedAt;
    }

    @Override
    public boolean equals(Object o) {
        if (this == o)
            return true;
        if (o == null || getClass() != o.getClass())
            return false;
        Product that = (Product) o;
        return Objects.equals(id, that.id);
    }

    @Override
    public int hashCode() {
        return Objects.hashCode(id);
    }
}
