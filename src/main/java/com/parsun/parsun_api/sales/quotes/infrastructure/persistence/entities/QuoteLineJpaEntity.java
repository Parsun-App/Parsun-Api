package com.parsun.parsun_api.sales.quotes.infrastructure.persistence.entities;

import jakarta.persistence.*;
import lombok.*;
import org.hibernate.annotations.JdbcTypeCode;
import org.hibernate.type.SqlTypes;

import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;

@Entity
@Table(name = "quote_lines")
@Getter
@Setter
@NoArgsConstructor
@EqualsAndHashCode(onlyExplicitlyIncluded = true)
public class QuoteLineJpaEntity {

    @Id
    @Column(name = "id", columnDefinition = "BINARY(16)", nullable = false)
    @JdbcTypeCode(SqlTypes.BINARY)
    @EqualsAndHashCode.Include
    private UUID id;

    @ManyToOne(fetch = FetchType.LAZY)
    @JoinColumn(name = "quote_id", nullable = false, columnDefinition = "BINARY(16)")
    private QuoteJpaEntity quote;

    @Column(name = "product_id", columnDefinition = "BINARY(16)", nullable = false)
    @JdbcTypeCode(SqlTypes.BINARY)
    private UUID productId;

    @Column(name = "product_name", length = 200, nullable = false)
    private String productName;

    @Column(name = "product_code", length = 50, nullable = false)
    private String productCode;

    @Column(name = "quantity", nullable = false, precision = 15, scale = 4)
    private BigDecimal quantity;

    @Column(name = "unit_price", nullable = false, precision = 15, scale = 2)
    private BigDecimal unitPrice;

    @Column(name = "line_total", nullable = false, precision = 15, scale = 2)
    private BigDecimal lineTotal;

    @Column(name = "sell_by_lot", nullable = false)
    private boolean sellByLot;

    @Column(name = "lot_type", length = 20)
    private String lotType;

    @Column(name = "units_per_lot")
    private Integer unitsPerLot;

    @Column(name = "base_quantity", nullable = false, precision = 15, scale = 4)
    private BigDecimal baseQuantity;

    @OneToOne(mappedBy = "line", cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.LAZY)
    private QuoteLineCategorySnapshotJpaEntity categorySnapshot;

    @OneToMany(mappedBy = "quoteLine", cascade = CascadeType.ALL, orphanRemoval = true, fetch = FetchType.LAZY)
    private List<QuoteAllocationJpaEntity> allocations = new ArrayList<>();

    public void setCategorySnapshot(UUID categoryId) {
        categorySnapshot = categoryId == null
                ? null
                : new QuoteLineCategorySnapshotJpaEntity(this, categoryId);
    }

    public UUID getCategoryIdSnapshot() {
        return categorySnapshot == null
                ? null
                : categorySnapshot.getCategoryId();
    }
}
