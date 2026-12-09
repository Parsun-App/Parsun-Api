package com.parsun.parsun_api.catalog.products.domain.repository;

import com.parsun.parsun_api.catalog.products.domain.entity.Product;
import com.parsun.parsun_api.shared.dto.PageResponse;

import java.util.Optional;
import java.util.Set;
import java.util.UUID;

public interface ProductRepository {
    Product save(Product product);
    Optional<Product> findById(UUID id);
    boolean existsByCode(String code);
    boolean existsByCodeAndIdNot(String code, UUID id);
    boolean existsByCategoryId(UUID categoryId);
    PageResponse<Product> findAllWithFilters(String search, UUID categoryId,
            Boolean active, Boolean composite, Boolean lowStock,
            Set<UUID> lowStockProductIds, int page, int size, String orderBy,
            String orderDir);
    PageResponse<Product> findAllForOrder(String search, UUID categoryId,
            Boolean composite, Boolean withStock, Set<UUID> allowedWarehouseIds,
            int page, int size);
    void delete(UUID id);
    void deleteComponentReferencesByProductId(UUID productId);
    Set<UUID> findIdsWithReferences(Set<UUID> ids);
    Set<UUID> findIdsByCategoryId(UUID categoryId);
    String generateNextCode();
}
