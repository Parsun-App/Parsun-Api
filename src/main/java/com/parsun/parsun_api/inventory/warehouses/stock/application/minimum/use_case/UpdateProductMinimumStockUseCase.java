package com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.use_case;

import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request.WarehouseMinimumStockItem;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.entity.WarehouseStock;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.WarehouseStockRepository;
import org.springframework.transaction.annotation.Transactional;

import java.util.List;
import java.util.UUID;

public class UpdateProductMinimumStockUseCase {

    private final WarehouseStockRepository stockRepository;

    public UpdateProductMinimumStockUseCase(
            WarehouseStockRepository stockRepository) {
        this.stockRepository = stockRepository;
    }

    @Transactional
    public void execute(UUID productId,
            List<WarehouseMinimumStockItem> items) {
        for (WarehouseMinimumStockItem item : items) {
            WarehouseStock stock = stockRepository
                    .findOrCreateByWarehouseIdAndProductIdForUpdate(
                            item.warehouseId(), productId);
            stock.setMinimumStock(item.minimumStock());
            stockRepository.save(stock);
        }
    }
}
