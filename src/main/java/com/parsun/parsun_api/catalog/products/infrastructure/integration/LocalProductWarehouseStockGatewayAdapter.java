package com.parsun.parsun_api.catalog.products.infrastructure.integration;

import com.parsun.parsun_api.catalog.products.application.ports.out.ProductWarehouseStockGateway;
import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProductStockQuery;
import org.springframework.stereotype.Component;
import java.util.List;
import java.util.UUID;

@Component
public class LocalProductWarehouseStockGatewayAdapter
        implements
            ProductWarehouseStockGateway {
    private final ProductStockQuery stocks;

    public LocalProductWarehouseStockGatewayAdapter(ProductStockQuery stocks) {
        this.stocks = stocks;
    }

    @Override
    public List<Stock> findByProductId(UUID productId) {
        return stocks.findByProductId(productId).stream()
                .map(stock -> new Stock(stock.warehouseId(),
                        stock.warehouseCode(), stock.warehouseName(),
                        stock.warehouseExists(), stock.quantity(),
                        stock.reserved(), stock.available(),
                        stock.minimumStock(), stock.lastMovementAt()))
                .toList();
    }
}
