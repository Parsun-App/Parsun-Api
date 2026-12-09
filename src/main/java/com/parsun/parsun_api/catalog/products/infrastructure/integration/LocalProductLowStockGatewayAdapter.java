package com.parsun.parsun_api.catalog.products.infrastructure.integration;

import com.parsun.parsun_api.catalog.products.application.ports.out.ProductLowStockGateway;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.WarehouseStockRepository;
import org.springframework.stereotype.Component;

import java.util.Set;
import java.util.UUID;
import java.util.stream.Collectors;

@Component
public class LocalProductLowStockGatewayAdapter implements ProductLowStockGateway {

    private static final java.math.BigDecimal DEFAULT_MINIMUM = java.math.BigDecimal
            .valueOf(5);

    private final WarehouseStockRepository stocks;

    public LocalProductLowStockGatewayAdapter(WarehouseStockRepository stocks) {
        this.stocks = stocks;
    }

    @Override
    public Set<UUID> allLowStockProductIds() {
        return Set.copyOf(stocks.findLowStockProductIds());
    }

    @Override
    public Set<UUID> lowStockProductIds(Set<UUID> productIds) {
        if (productIds == null || productIds.isEmpty()) {
            return Set.of();
        }
        return stocks.findAllByProductIdIn(productIds).stream()
                .filter(stock -> stock.getQuantity().signum() > 0
                        && stock.getQuantity().compareTo(
                                effectiveMinimum(stock.getMinimumStock())) <= 0)
                .map(stock -> stock.getProductId())
                .collect(Collectors.toSet());
    }

    private java.math.BigDecimal effectiveMinimum(
            java.math.BigDecimal minimumStock) {
        return minimumStock != null && minimumStock.signum() > 0
                ? minimumStock
                : DEFAULT_MINIMUM;
    }
}
