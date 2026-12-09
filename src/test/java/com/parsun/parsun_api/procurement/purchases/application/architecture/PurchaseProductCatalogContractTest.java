package com.parsun.parsun_api.procurement.purchases.application.architecture;

import com.parsun.parsun_api.catalog.categories.application.ports.in.ProductCategoryQuery;
import com.parsun.parsun_api.catalog.products.application.queries.services.RepositoryPurchaseProductCatalogQuery;
import com.parsun.parsun_api.catalog.products.domain.entity.Product;
import com.parsun.parsun_api.catalog.products.domain.repository.ProductRepository;
import com.parsun.parsun_api.procurement.purchases.infrastructure.integration.LocalPurchaseProductCatalogGateway;
import com.parsun.parsun_api.shared.dto.PageResponse;
import org.junit.jupiter.api.Test;
import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.Mockito.*;

class PurchaseProductCatalogContractTest {
    @Test
    void shouldKeepActiveNonCompositeFiltersAndCategoryFallbackAcrossPublicContracts() {
        var products = mock(ProductRepository.class);
        var categories = mock(ProductCategoryQuery.class);
        var productId = UUID.randomUUID();
        var categoryId = UUID.randomUUID();
        var product = Product.reconstitute(productId, "P-1", "Tea", null,
                categoryId, false, true, null, new BigDecimal("9.25"),
                List.of(), List.of(), LocalDateTime.now(), LocalDateTime.now());
        when(products.findAllWithFilters("tea", categoryId, true, false, null, null,
                1, 20, "name", "asc"))
                .thenReturn(new PageResponse<>(List.of(product), 25, 2, 20, 1,
                        false, true, false));
        when(categories.findById(categoryId)).thenReturn(Optional.empty());
        var gateway = new LocalPurchaseProductCatalogGateway(
                new RepositoryPurchaseProductCatalogQuery(products),
                categories);
        var result = gateway.find("tea", categoryId, 1, 20);
        assertEquals("", result.content().getFirst().categoryName());
        assertEquals(productId, result.content().getFirst().id());
        assertEquals(new BigDecimal("9.25"),
                result.content().getFirst().purchasePrice());
        assertEquals(25, result.totalElements());
        verify(products).findAllWithFilters("tea", categoryId, true, false, null,
                null, 1, 20, "name", "asc");
        when(categories.findById(categoryId)).thenReturn(Optional
                .of(new ProductCategoryQuery.Entry(categoryId, "Drinks")));
        assertEquals("Drinks", gateway.find("tea", categoryId, 1, 20).content()
                .getFirst().categoryName());
    }
}
