package com.parsun.parsun_api.procurement.purchases.returns.infrastructure.integration;

import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProviderReturnInventoryApi;
import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProviderReturnStockCommand;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnInventoryGateway;
import org.springframework.stereotype.Component;

@Component
public class LocalPurchaseReturnInventoryGateway
        implements
            PurchaseReturnInventoryGateway {

    private final ProviderReturnInventoryApi inventory;

    public LocalPurchaseReturnInventoryGateway(
            ProviderReturnInventoryApi inventory) {
        this.inventory = inventory;
    }

    @Override
    public void deductStock(Command command) {
        inventory.deductStock(toCommand(command));
    }

    @Override
    public void restoreStock(Command command) {
        inventory.restoreStock(toCommand(command));
    }

    private ProviderReturnStockCommand toCommand(Command command) {
        return new ProviderReturnStockCommand(command.returnId(),
                command.returnNumber(), command.userName(),
                command.allocations().stream()
                        .map(allocation -> new ProviderReturnStockCommand.Allocation(
                                allocation.warehouseId(),
                                allocation.productId(), allocation.quantity()))
                        .toList());
    }
}
