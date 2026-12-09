package com.parsun.parsun_api.catalog.products.infrastructure.persistence.entities;

import com.parsun.parsun_api.catalog.products.domain.entity.Product;
import com.parsun.parsun_api.catalog.products.domain.valueobjects.LotType;
import com.parsun.parsun_api.catalog.products.domain.valueobjects.ProductPrice;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import jakarta.persistence.*;
import lombok.*;
import org.hibernate.annotations.BatchSize;
import org.hibernate.annotations.JdbcTypeCode;
import org.hibernate.type.SqlTypes;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

import java.util.UUID;

@Entity
@Table(name = "products", indexes = {
        @Index(name = "idx_product_code", columnList = "code"),
        @Index(name = "idx_product_category", columnList = "category_id"),
        @Index(name = "idx_product_active", columnList = "active")})
@Getter
@Setter
@NoArgsConstructor
@EqualsAndHashCode(onlyExplicitlyIncluded = true)
public class ProductEntity {

    @Id
    @Column(name = "id", columnDefinition = "BINARY(16)")
    @JdbcTypeCode(SqlTypes.BINARY)
    @EqualsAndHashCode.Include
    private UUID id;

    @Column(name = "code", length = 50, nullable = false, unique = true)
    private String code;

    @Column(name = "name", length = 200, nullable = false)
    private String name;

    @Column(name = "description", length = 500)
    private String description;

    @Column(name = "category_id", nullable = false, columnDefinition = "BINARY(16)")
    @JdbcTypeCode(SqlTypes.BINARY)
    private UUID categoryId;

    @Column(name = "composite", nullable = false)
    private boolean composite;

    @Column(name = "base_unit", length = 20, nullable = false)
    private String baseUnit = "UNIT";

    @Column(name = "sell_by_lot", nullable = false)
    private boolean sellByLot;

    @Column(name = "lot_type", length = 20)
    private String lotType;

    @Column(name = "units_per_lot")
    private Integer unitsPerLot;

    @Column(name = "tax_rate", precision = 5, scale = 2, nullable = false)
    private BigDecimal taxRate = BigDecimal.ZERO;

    @Column(name = "active", nullable = false)
    private boolean active;

    @Column(name = "photo", length = 500)
    private String photo;

    @Column(name = "purchase_price")
    private BigDecimal purchasePrice;

    @Column(name = "created_at", nullable = false, updatable = false)
    private LocalDateTime createdAt;

    @Column(name = "updated_at", nullable = false)
    private LocalDateTime updatedAt;

    @BatchSize(size = 100)
    @OneToMany(mappedBy = "product", cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.LAZY)
    private List<ProductComponentEntity> components = new ArrayList<>();

    @BatchSize(size = 100)
    @OneToMany(mappedBy = "product", cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.LAZY)
    private Set<ProductPriceEntity> productPrices = new HashSet<>();

    public static ProductEntity fromDomain(Product product) {
        ProductEntity entity = new ProductEntity();
        entity.id = product.getId();
        entity.code = product.getCode();
        entity.name = product.getName();
        entity.description = product.getDescription();
        entity.categoryId = product.getCategoryId();
        entity.composite = product.isComposite();
        entity.baseUnit = product.getBaseUnit().name();
        entity.sellByLot = product.isSellByLot();
        entity.lotType = product.getLotType() != null
                ? product.getLotType().name()
                : null;
        entity.unitsPerLot = product.getUnitsPerLot();
        entity.taxRate = product.getTaxRate();
        entity.active = product.isActive();
        entity.photo = product.getPhoto();
        entity.purchasePrice = product.getPurchasePrice();
        entity.createdAt = product.getCreatedAt();
        entity.updatedAt = product.getUpdatedAt();
        entity.components = product.getComponents().stream()
                .map(c -> ProductComponentEntity.fromDomain(c, entity))
                .collect(java.util.stream.Collectors
                        .toCollection(ArrayList::new));
        return entity;
    }

    public void applyPrices(List<ProductPrice> prices,
            Set<UUID> existingPriceTypeIds) {
        this.productPrices.clear();
        prices.forEach(p -> {
            if (existingPriceTypeIds.contains(p.getPriceTypeId())) {
                this.productPrices.add(ProductPriceEntity.fromDomain(p, this));
            }
        });
    }

    public void updateFromDomain(Product product,
            Set<UUID> existingPriceTypeIds) {
        this.name = product.getName();
        this.description = product.getDescription();
        this.categoryId = product.getCategoryId();
        this.composite = product.isComposite();
        this.baseUnit = product.getBaseUnit().name();
        this.sellByLot = product.isSellByLot();
        this.lotType = product.getLotType() != null
                ? product.getLotType().name()
                : null;
        this.unitsPerLot = product.getUnitsPerLot();
        this.taxRate = product.getTaxRate();
        this.active = product.isActive();
        this.photo = product.getPhoto();
        this.purchasePrice = product.getPurchasePrice();
        this.updatedAt = product.getUpdatedAt();
        this.components.clear();
        product.getComponents().forEach(c -> this.components
                .add(ProductComponentEntity.fromDomain(c, this)));
        applyPrices(product.getProductPrices(), existingPriceTypeIds);
    }

    public Product toDomain() {
        var domainComponents = this.components.stream()
                .map(ProductComponentEntity::toDomain).toList();
        var domainPrices = this.productPrices.stream()
                .map(ProductPriceEntity::toDomain).toList();
        return Product.reconstitute(id, code, name, description, categoryId,
                composite, UnitOfMeasure.fromOrNull(baseUnit) != null
                        ? UnitOfMeasure.fromOrNull(baseUnit)
                        : UnitOfMeasure.UNIT,
                sellByLot, LotType.fromOrNull(lotType), unitsPerLot, active,
                photo, purchasePrice, taxRate, domainComponents, domainPrices,
                createdAt, updatedAt);
    }
}
