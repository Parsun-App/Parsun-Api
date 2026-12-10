package com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in;

public interface ProviderReturnInventoryApi {

    void deductStock(ProviderReturnStockCommand command);

    void restoreStock(ProviderReturnStockCommand command);
}
