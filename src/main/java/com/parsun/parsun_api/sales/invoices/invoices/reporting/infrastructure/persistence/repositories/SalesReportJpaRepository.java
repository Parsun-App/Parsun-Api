package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories;

import com.parsun.parsun_api.sales.invoices.invoices.infrastructure.persistence.entities.InvoiceEntity;
import org.springframework.data.jpa.repository.JpaRepository;
import org.springframework.data.jpa.repository.Query;
import org.springframework.data.repository.query.Param;

import java.time.LocalDate;
import java.util.Collection;
import java.util.List;
import java.util.UUID;

public interface SalesReportJpaRepository
        extends
            JpaRepository<InvoiceEntity, UUID> {

    @Query("""
            SELECT i.customerId, i.customerName, COUNT(DISTINCT i.id),
                   COALESCE(SUM(l.quantity), 0),
                   COALESCE(SUM(l.lineTotal), 0),
                   COALESCE(SUM(l.returnedQuantity * l.unitPrice), 0)
            FROM InvoiceLineEntity l JOIN l.invoice i
            WHERE i.status IN ('DRAFT', 'PAID', 'PENDING_PAYMENT', 'PARTIALLY_PAID', 'FULLY_RETURNED')
            AND (:dateFrom IS NULL OR i.issueDate >= :dateFrom)
            AND (:dateTo IS NULL OR i.issueDate <= :dateTo)
            AND (:customerIds IS NULL OR i.customerId IN :customerIds)
            GROUP BY i.customerId, i.customerName
            """)
    List<Object[]> aggregateByCustomer(@Param("dateFrom") LocalDate dateFrom,
            @Param("dateTo") LocalDate dateTo,
            @Param("customerIds") List<UUID> customerIds);

    @Query("""
            SELECT i.customerId, l.productId, MAX(l.productCode),
                   MAX(l.productName), COUNT(DISTINCT i.id),
                   COALESCE(SUM(l.quantity), 0),
                   COALESCE(SUM(l.returnedQuantity), 0),
                   COALESCE(SUM(l.lineTotal), 0),
                   COALESCE(SUM(l.returnedQuantity * l.unitPrice), 0)
            FROM InvoiceLineEntity l JOIN l.invoice i
            WHERE i.status IN ('DRAFT', 'PAID', 'PENDING_PAYMENT', 'PARTIALLY_PAID', 'FULLY_RETURNED')
            AND (:dateFrom IS NULL OR i.issueDate >= :dateFrom)
            AND (:dateTo IS NULL OR i.issueDate <= :dateTo)
            AND (:customerIds IS NULL OR i.customerId IN :customerIds)
            GROUP BY i.customerId, l.productId
            """)
    List<Object[]> detailByCustomerProduct(
            @Param("dateFrom") LocalDate dateFrom,
            @Param("dateTo") LocalDate dateTo,
            @Param("customerIds") List<UUID> customerIds);

    @Query("""
            SELECT p.id, p.baseUnit
            FROM ProductEntity p
            WHERE p.id IN :productIds
            """)
    List<Object[]> unitsByProductIds(
            @Param("productIds") Collection<UUID> productIds);
}
