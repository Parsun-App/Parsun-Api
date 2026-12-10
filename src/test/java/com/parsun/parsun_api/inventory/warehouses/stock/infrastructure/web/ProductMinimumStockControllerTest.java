package com.parsun.parsun_api.inventory.warehouses.stock.infrastructure.web;

import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request.UpdateProductMinimumStockRequest;
import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request.WarehouseMinimumStockItem;
import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.use_case.UpdateProductMinimumStockUseCase;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.mockito.Mockito.verify;

@ExtendWith(MockitoExtension.class)
@DisplayName("ProductMinimumStockController Tests")
class ProductMinimumStockControllerTest {

    @Mock
    private UpdateProductMinimumStockUseCase updateProductMinimumStockUseCase;

    @InjectMocks
    private ProductMinimumStockController controller;

    @Test
    @DisplayName("updates all minimums with one request")
    void shouldUpdateAllMinimumsInOneRequest() {
        UUID productId = UUID.randomUUID();
        UpdateProductMinimumStockRequest request = new UpdateProductMinimumStockRequest(
                List.of(new WarehouseMinimumStockItem(UUID.randomUUID(),
                        new BigDecimal("2"))));

        ResponseEntity<Void> result = controller.update(productId, request);

        assertEquals(HttpStatus.NO_CONTENT, result.getStatusCode());
        verify(updateProductMinimumStockUseCase).execute(productId,
                request.items());
    }
}
