package com.parsun.parsun_api.procurement.purchases.returns.infrastructure.persistence.adapters;

import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLine;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLineAllocation;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnId;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnNumber;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnType;
import com.parsun.parsun_api.procurement.purchases.returns.infrastructure.persistence.entities.PurchaseReturnEntity;
import com.parsun.parsun_api.procurement.purchases.returns.infrastructure.persistence.entities.PurchaseReturnLineAllocationEntity;
import com.parsun.parsun_api.procurement.purchases.returns.infrastructure.persistence.entities.PurchaseReturnLineEntity;
import com.parsun.parsun_api.procurement.purchases.returns.infrastructure.persistence.entities.PurchaseReturnNumberSequenceEntity;
import com.parsun.parsun_api.shared.dto.PageResponse;
import jakarta.persistence.EntityManager;
import jakarta.persistence.LockModeType;
import jakarta.persistence.TypedQuery;
import org.springframework.stereotype.Repository;

import java.time.LocalDate;
import java.util.List;
import java.util.Objects;
import java.util.Optional;
import java.util.UUID;
import java.util.function.Function;
import java.util.stream.Collectors;

@Repository
public class JpaPurchaseReturnRepository implements PurchaseReturnRepository {

    private final EntityManager entityManager;

    public JpaPurchaseReturnRepository(EntityManager entityManager) {
        this.entityManager = entityManager;
    }

    @Override
    public PurchaseReturn save(PurchaseReturn purchaseReturn) {
        PurchaseReturnEntity entity = toEntity(purchaseReturn);
        if (findJpaEntity(purchaseReturn.getId().value()).isEmpty()) {
            entityManager.persist(entity);
        } else {
            entity = entityManager.merge(entity);
        }
        return toDomain(entity);
    }

    @Override
    public Optional<PurchaseReturn> findById(PurchaseReturnId id) {
        return findJpaEntity(id.value()).map(this::toDomain);
    }

    @Override
    public List<PurchaseReturn> findByPurchaseId(UUID purchaseId) {
        return entityManager.createQuery("""
                SELECT DISTINCT r FROM PurchaseReturnEntity r
                LEFT JOIN FETCH r.lines
                WHERE r.purchaseId = :purchaseId
                ORDER BY r.createdAt DESC
                """, PurchaseReturnEntity.class)
                .setParameter("purchaseId", purchaseId)
                .getResultList().stream().map(this::toDomain).toList();
    }

    @Override
    public PageResponse<PurchaseReturn> findPageWithFilters(LocalDate dateFrom,
            LocalDate dateTo, UUID supplierId, UUID purchaseId, String search,
            String returnType, int page, int size, String orderBy,
            String orderDir) {
        StringBuilder where = new StringBuilder(" WHERE 1=1");
        if (dateFrom != null) {
            where.append(" AND r.createdAt >= :dateFrom");
        }
        if (dateTo != null) {
            where.append(" AND r.createdAt <= :dateTo");
        }
        if (supplierId != null) {
            where.append(" AND r.supplierId = :supplierId");
        }
        if (purchaseId != null) {
            where.append(" AND r.purchaseId = :purchaseId");
        }
        if (returnType != null && !returnType.isBlank()) {
            where.append(" AND r.returnType = :returnType");
        }
        boolean hasSearch = search != null && !search.isBlank();
        if (hasSearch) {
            where.append("""
                     AND (LOWER(r.returnNumber) LIKE :search
                        OR LOWER(r.reason) LIKE :search
                        OR EXISTS (SELECT 1 FROM PurchaseEntity p WHERE p.id = r.purchaseId
                            AND (LOWER(p.purchaseNumber) LIKE :search
                                OR LOWER(p.supplierName) LIKE :search)))
                    """);
        }
        String searchPattern = hasSearch
                ? "%" + search.trim().toLowerCase() + "%"
                : "";

        TypedQuery<Long> countQuery = entityManager.createQuery(
                "SELECT COUNT(r) FROM PurchaseReturnEntity r" + where,
                Long.class);
        bindFilters(countQuery, dateFrom, dateTo, supplierId, purchaseId,
                returnType, searchPattern, hasSearch);
        long totalElements = countQuery.getSingleResult();
        int totalPages = (int) Math.ceil((double) totalElements / size);

        if (totalElements == 0 || page * (long) size >= totalElements) {
            return new PageResponse<>(List.of(), totalElements, totalPages,
                    size, page, page == 0, page >= totalPages - 1, true);
        }

        boolean desc = "desc".equalsIgnoreCase(orderDir);
        String order = " ORDER BY " + orderProperty(orderBy)
                + (desc ? " DESC" : " ASC") + ", r.id "
                + (desc ? "DESC" : "ASC");
        TypedQuery<PurchaseReturnEntity> query = entityManager.createQuery(
                "SELECT r FROM PurchaseReturnEntity r" + where + order,
                PurchaseReturnEntity.class);
        bindFilters(query, dateFrom, dateTo, supplierId, purchaseId,
                returnType, searchPattern, hasSearch);
        query.setFirstResult(page * size);
        query.setMaxResults(size);

        List<UUID> orderedIds = query.getResultList().stream()
                .map(PurchaseReturnEntity::getId).toList();
        List<PurchaseReturn> content = entityManager.createQuery("""
                SELECT DISTINCT r FROM PurchaseReturnEntity r
                LEFT JOIN FETCH r.lines
                WHERE r.id IN :ids
                """, PurchaseReturnEntity.class)
                .setParameter("ids", orderedIds)
                .getResultList().stream()
                .collect(Collectors.toMap(PurchaseReturnEntity::getId,
                        Function.identity()))
                .values().stream().map(this::toDomain).toList();

        return new PageResponse<>(content, totalElements, totalPages, size,
                page, page == 0, page >= totalPages - 1, content.isEmpty());
    }

    private static String orderProperty(String orderBy) {
        return switch (orderBy == null ? "" : orderBy) {
            case "returnNumber" -> "r.returnNumber";
            case "returnType" -> "r.returnType";
            case "total" -> "r.total";
            default -> "r.createdAt";
        };
    }

    private static void bindFilters(TypedQuery<?> query, LocalDate dateFrom,
            LocalDate dateTo, UUID supplierId, UUID purchaseId,
            String returnType, String searchPattern, boolean hasSearch) {
        if (dateFrom != null) {
            query.setParameter("dateFrom", dateFrom.atStartOfDay());
        }
        if (dateTo != null) {
            query.setParameter("dateTo", dateTo.atTime(23, 59, 59));
        }
        if (supplierId != null) {
            query.setParameter("supplierId", supplierId);
        }
        if (purchaseId != null) {
            query.setParameter("purchaseId", purchaseId);
        }
        if (returnType != null && !returnType.isBlank()) {
            query.setParameter("returnType", returnType);
        }
        if (hasSearch) {
            query.setParameter("search", searchPattern);
        }
    }

    @Override
    public void delete(PurchaseReturnId id) {
        findJpaEntity(id.value()).ifPresent(entityManager::remove);
    }

    @Override
    public int getNextSequenceForYear(int year) {
        PurchaseReturnNumberSequenceEntity sequence = entityManager.find(
                PurchaseReturnNumberSequenceEntity.class, year,
                LockModeType.PESSIMISTIC_WRITE);
        if (sequence == null) {
            sequence = new PurchaseReturnNumberSequenceEntity();
            sequence.setYear(year);
            sequence.setNextValue(0);
        }
        int next = sequence.getNextValue() + 1;
        sequence.setNextValue(next);
        entityManager.merge(sequence);
        return next;
    }

    @Override
    public long countByPurchaseReturnNumber(String returnNumber) {
        return entityManager.createQuery("""
                SELECT COUNT(r) FROM PurchaseReturnEntity r
                WHERE r.returnNumber = :returnNumber
                """, Long.class)
                .setParameter("returnNumber", returnNumber).getSingleResult();
    }

    private Optional<PurchaseReturnEntity> findJpaEntity(UUID id) {
        PurchaseReturnEntity entity = entityManager.find(
                PurchaseReturnEntity.class, id);
        if (entity != null) {
            entity.getLines().forEach(line -> line.getAllocations().size());
        }
        return Optional.ofNullable(entity);
    }

    private PurchaseReturnEntity toEntity(PurchaseReturn purchaseReturn) {
        PurchaseReturnEntity entity = new PurchaseReturnEntity();
        entity.setId(purchaseReturn.getId().value());
        entity.setReturnNumber(purchaseReturn.getReturnNumber().value());
        entity.setPurchaseId(purchaseReturn.getPurchaseId());
        entity.setSupplierId(purchaseReturn.getSupplierId());
        entity.setReturnType(purchaseReturn.getReturnType().name());
        entity.setReason(purchaseReturn.getReason());
        entity.setTotal(purchaseReturn.getTotal());
        entity.setCreatedBy(purchaseReturn.getCreatedBy());
        entity.setCreatedByName(purchaseReturn.getCreatedByName());
        entity.setCreatedAt(purchaseReturn.getCreatedAt());
        entity.setUpdatedAt(purchaseReturn.getUpdatedAt());

        List<PurchaseReturnLineEntity> lineEntities = purchaseReturn
                .getLines().stream()
                .map(line -> toLineEntity(line, entity)).toList();
        entity.getLines().clear();
        entity.getLines().addAll(lineEntities);
        return entity;
    }

    private PurchaseReturnLineEntity toLineEntity(PurchaseReturnLine line,
            PurchaseReturnEntity returnEntity) {
        PurchaseReturnLineEntity entity = new PurchaseReturnLineEntity();
        entity.setId(UUID.randomUUID());
        entity.setPurchaseReturn(returnEntity);
        entity.setPurchaseLineId(line.getPurchaseLineId());
        entity.setProductId(line.getProductId());
        entity.setQuantity(line.getQuantity());
        entity.setUnitCost(line.getUnitCost());
        entity.setLineTotal(line.getSubtotal());

        List<PurchaseReturnLineAllocationEntity> allocations = line
                .getAllocations().stream()
                .map(allocation -> toAllocationEntity(allocation, entity))
                .toList();
        entity.getAllocations().clear();
        entity.getAllocations().addAll(allocations);
        return entity;
    }

    private PurchaseReturnLineAllocationEntity toAllocationEntity(
            PurchaseReturnLineAllocation allocation,
            PurchaseReturnLineEntity line) {
        PurchaseReturnLineAllocationEntity entity = new PurchaseReturnLineAllocationEntity();
        entity.setId(allocation.getId());
        entity.setPurchaseReturnLine(line);
        entity.setWarehouseId(allocation.getWarehouseId());
        entity.setAllocated(allocation.getAllocated());
        return entity;
    }

    private PurchaseReturn toDomain(PurchaseReturnEntity entity) {
        List<PurchaseReturnLine> lines = entity.getLines().stream()
                .map(this::toLineDomain).toList();
        return PurchaseReturn.reconstitute(
                PurchaseReturnId.of(entity.getId()),
                new PurchaseReturnNumber(entity.getReturnNumber()),
                entity.getPurchaseId(), entity.getSupplierId(),
                PurchaseReturnType.valueOf(entity.getReturnType()),
                entity.getReason(), entity.getTotal(), lines,
                entity.getCreatedBy(), entity.getCreatedByName(),
                entity.getCreatedAt(), entity.getUpdatedAt());
    }

    private PurchaseReturnLine toLineDomain(PurchaseReturnLineEntity entity) {
        List<PurchaseReturnLineAllocation> allocations = entity
                .getAllocations().stream()
                .map(a -> PurchaseReturnLineAllocation.reconstitute(a.getId(),
                        a.getWarehouseId(), a.getAllocated()))
                .toList();
        return PurchaseReturnLine.create(entity.getPurchaseLineId(),
                entity.getProductId(), entity.getQuantity(),
                entity.getUnitCost(), entity.getLineTotal(), allocations);
    }
}
