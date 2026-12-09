package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories;

import com.parsun.parsun_api.sales.invoices.invoices.infrastructure.persistence.entities.InvoiceEntity;
import org.springframework.data.domain.Pageable;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

import java.time.LocalDate;
import java.util.Collection;
import java.util.List;
import java.util.UUID;

public interface TopProductsReportJpaRepository
        extends
            JpaRepository<InvoiceEntity, UUID> {

    @Query("""
            SELECT l.productId, MAX(l.productCode), MAX(l.productName),
                   COUNT(DISTINCT i.id),
                   COALESCE(SUM(l.quantity), 0),
                   COALESCE(SUM(l.returnedQuantity), 0),
                   COALESCE(SUM(l.lineTotal), 0),
                   COALESCE(SUM(l.returnedQuantity * l.unitPrice), 0)
            FROM InvoiceLineEntity l JOIN l.invoice i
            WHERE i.status IN ('DRAFT', 'PAID', 'PENDING_PAYMENT', 'PARTIALLY_PAID', 'FULLY_RETURNED')
            AND (:dateFrom IS NULL OR i.issueDate >= :dateFrom)
            AND (:dateTo IS NULL OR i.issueDate <= :dateTo)
            GROUP BY l.productId
            ORDER BY SUM(l.quantity) DESC, SUM(l.lineTotal) DESC
            """)
    List<Object[]> findBestSellers(
            @Param("dateFrom") LocalDate dateFrom,
            @Param("dateTo") LocalDate dateTo,
            Pageable pageable);

    @Query("""
            SELECT l.productId, MAX(l.productCode), MAX(l.productName),
                   COUNT(DISTINCT i.id),
                   COALESCE(SUM(l.quantity), 0),
                   COALESCE(SUM(l.returnedQuantity), 0),
                   COALESCE(SUM(l.lineTotal), 0),
                   COALESCE(SUM(l.returnedQuantity * l.unitPrice), 0)
            FROM InvoiceLineEntity l JOIN l.invoice i JOIN ProductEntity p ON p.id = l.productId
            WHERE i.status IN ('DRAFT', 'PAID', 'PENDING_PAYMENT', 'PARTIALLY_PAID', 'FULLY_RETURNED')
            AND (:dateFrom IS NULL OR i.issueDate >= :dateFrom)
            AND (:dateTo IS NULL OR i.issueDate <= :dateTo)
            AND p.categoryId IN :categoryIds
            GROUP BY l.productId
            ORDER BY SUM(l.quantity) DESC, SUM(l.lineTotal) DESC
            """)
    List<Object[]> findBestSellersByCategory(
            @Param("dateFrom") LocalDate dateFrom,
            @Param("dateTo") LocalDate dateTo,
            @Param("categoryIds") List<UUID> categoryIds,
            Pageable pageable);

    @Query("""
            SELECT w.productId, COALESCE(SUM(w.quantity), 0)
            FROM WarehouseStockEntity w
            WHERE w.productId IN :productIds
            GROUP BY w.productId
            """)
    List<Object[]> stockByProductIds(
            @Param("productIds") Collection<UUID> productIds);

    @Query("""
            SELECT p.id, p.baseUnit
            FROM ProductEntity p
            WHERE p.id IN :productIds
            """)
    List<Object[]> unitsByProductIds(
            @Param("productIds") Collection<UUID> productIds);
}
