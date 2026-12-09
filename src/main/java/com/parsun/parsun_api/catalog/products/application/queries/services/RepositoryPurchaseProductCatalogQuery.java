package com.parsun.parsun_api.catalog.products.application.queries.services;

import com.parsun.parsun_api.catalog.products.application.ports.in.PurchaseProductCatalogQuery;
import com.parsun.parsun_api.catalog.products.domain.repository.ProductRepository;
import com.parsun.parsun_api.shared.dto.PageResponse;
import java.util.UUID;

public class RepositoryPurchaseProductCatalogQuery
        implements
            PurchaseProductCatalogQuery {
    private final ProductRepository products;

    public RepositoryPurchaseProductCatalogQuery(ProductRepository products) {
        this.products = products;
    }

    @Override
    public PageResponse<Entry> find(String search, UUID categoryId, int page,
            int size) {
        var result = products.findAllWithFilters(search, categoryId, true,
                false, null, null, page, size, "name", "asc");
        var content = result.content().stream()
                .map(product -> new Entry(product.getId(), product.getCode(),
                        product.getName(), product.getCategoryId(),
                        product.isActive(), product.getPurchasePrice(),
                        product.getBaseUnit() != null
                                ? product.getBaseUnit().name()
                                : "UNIT",
                        product.isSellByLot(),
                        product.getLotType() != null
                                ? product.getLotType().name()
                                : null,
                        product.getUnitsPerLot()))
                .toList();
        return new PageResponse<>(content, result.totalElements(),
                result.totalPages(), result.size(), result.number(),
                result.first(), result.last(), result.empty());
    }
}
