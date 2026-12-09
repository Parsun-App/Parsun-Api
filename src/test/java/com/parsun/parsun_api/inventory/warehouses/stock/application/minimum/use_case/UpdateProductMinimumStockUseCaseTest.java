package com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.use_case;

import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request.WarehouseMinimumStockItem;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.entity.WarehouseStock;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.WarehouseStockRepository;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
@DisplayName("UpdateProductMinimumStockUseCase Tests")
class UpdateProductMinimumStockUseCaseTest {

    @Mock
    private WarehouseStockRepository stockRepository;

    @InjectMocks
    private UpdateProductMinimumStockUseCase useCase;

    @Test
    @DisplayName("updates every warehouse minimum in a single execution")
    void shouldUpdateEveryWarehouseMinimum() {
        UUID productId = UUID.randomUUID();
        UUID firstWarehouse = UUID.randomUUID();
        UUID secondWarehouse = UUID.randomUUID();
        WarehouseStock first = WarehouseStock.create(firstWarehouse, productId);
        WarehouseStock second = WarehouseStock.create(secondWarehouse,
                productId);

        when(stockRepository.findOrCreateByWarehouseIdAndProductIdForUpdate(
                firstWarehouse, productId)).thenReturn(first);
        when(stockRepository.findOrCreateByWarehouseIdAndProductIdForUpdate(
                secondWarehouse, productId)).thenReturn(second);
        when(stockRepository.save(any(WarehouseStock.class)))
                .thenAnswer(invocation -> invocation.getArgument(0));

        useCase.execute(productId, List.of(
                new WarehouseMinimumStockItem(firstWarehouse,
                        new BigDecimal("5")),
                new WarehouseMinimumStockItem(secondWarehouse,
                        new BigDecimal("0"))));

        assertEquals(new BigDecimal("5"), first.getMinimumStock());
        assertEquals(new BigDecimal("0"), second.getMinimumStock());
        verify(stockRepository, times(2)).save(any(WarehouseStock.class));
    }
}
