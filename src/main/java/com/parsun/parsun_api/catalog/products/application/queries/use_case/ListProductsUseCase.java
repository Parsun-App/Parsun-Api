package com.parsun.parsun_api.catalog.products.application.queries.use_case;

import com.parsun.parsun_api.catalog.products.application.ports.out.ProductCategoryGateway;
import com.parsun.parsun_api.catalog.products.application.ports.out.ProductLowStockGateway;
import com.parsun.parsun_api.catalog.products.application.dto.response.ProductListResponse;
import com.parsun.parsun_api.catalog.products.application.mappers.ProductMapper;
import com.parsun.parsun_api.catalog.products.domain.repository.ProductRepository;
import com.parsun.parsun_api.shared.dto.PageResponse;
import org.springframework.transaction.annotation.Transactional;
import com.parsun.parsun_api.shared.domain.valueobjects.DocumentAction;
import com.parsun.parsun_api.shared.dto.PageResponses;

import java.util.List;
import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

public class ListProductsUseCase {

    private final ProductRepository productRepository;
    private final ProductCategoryGateway categoryRepository;
    private final ProductMapper productMapper;
    private final ProductLowStockGateway lowStockGateway;

    public ListProductsUseCase(ProductRepository productRepository,
            ProductCategoryGateway categoryRepository,
            ProductMapper productMapper,
            ProductLowStockGateway lowStockGateway) {
        this.productRepository = productRepository;
        this.categoryRepository = categoryRepository;
        this.productMapper = productMapper;
        this.lowStockGateway = lowStockGateway;
    }

    @Transactional(readOnly = true)
    public PageResponse<ProductListResponse> execute(String search,
            UUID categoryId, Boolean active, Boolean composite,
            Boolean lowStock, int page, int size, String orderBy,
            String orderDir) {
        PageResponse<com.parsun.parsun_api.catalog.products.domain.entity.Product> result = productRepository
                .findAllWithFilters(search, categoryId, active, composite,
                        lowStock,
                        lowStock == null
                                ? null
                                : lowStockGateway.allLowStockProductIds(),
                        page, size, orderBy, orderDir);

        Set<UUID> productIds = result.content().stream().map(
                com.parsun.parsun_api.catalog.products.domain.entity.Product::getId)
                .collect(Collectors.toSet());

        Set<UUID> idsWithReferences = productRepository
                .findIdsWithReferences(productIds);
        Set<UUID> lowStockIds = lowStockGateway.lowStockProductIds(productIds);

        List<ProductListResponse> content = result.content().stream()
                .map(product -> {
                    String categoryName = categoryRepository
                            .findById(product.getCategoryId())
                            .map(c -> c.name()).orElse("");
                    boolean deletable = !idsWithReferences
                            .contains(product.getId());
                    return productMapper.toListResponse(product, categoryName,
                            deletable, lowStockIds.contains(product.getId()));
                }).toList();

        return new PageResponse<>(content, result.totalElements(),
                result.totalPages(), result.size(), result.number(),
                result.first(), result.last(), result.empty());
    }

    public PageResponse<ProductListResponse> execute(String search,
            UUID categoryId, Boolean active, Boolean composite,
            Boolean lowStock, int page, int size, String orderBy,
            String orderDir, DocumentAction action) {
        if (action != DocumentAction.DELETE) {
            return execute(search, categoryId, active, composite, lowStock,
                    page, size, orderBy, orderDir);
        }
        var all = execute(search, categoryId, active, composite, lowStock, 0,
                Integer.MAX_VALUE, orderBy, orderDir);
        return PageResponses.filterAndPage(all.content(),
                ProductListResponse::deletable, page, size);
    }
}
