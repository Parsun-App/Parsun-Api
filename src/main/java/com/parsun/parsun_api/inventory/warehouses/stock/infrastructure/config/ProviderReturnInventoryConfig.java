package com.parsun.parsun_api.inventory.warehouses.stock.infrastructure.config;

import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProviderReturnInventoryApi;
import com.parsun.parsun_api.inventory.warehouses.stock.application.providerreturns.services.ProviderReturnInventoryService;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.StockMovementRepository;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.WarehouseStockRepository;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class ProviderReturnInventoryConfig {

    @Bean
    public ProviderReturnInventoryApi providerReturnInventoryApi(
            WarehouseStockRepository stocks,
            StockMovementRepository movements) {
        return new ProviderReturnInventoryService(stocks, movements);
    }
}
