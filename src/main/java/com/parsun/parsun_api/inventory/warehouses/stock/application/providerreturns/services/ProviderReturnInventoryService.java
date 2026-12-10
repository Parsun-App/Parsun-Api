package com.parsun.parsun_api.inventory.warehouses.stock.application.providerreturns.services;

import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProviderReturnInventoryApi;
import com.parsun.parsun_api.inventory.warehouses.stock.application.ports.in.ProviderReturnStockCommand;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.entity.StockMovement;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.entity.WarehouseStock;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.StockMovementRepository;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.repository.WarehouseStockRepository;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.valueobjects.MovementType;
import com.parsun.parsun_api.inventory.warehouses.stock.domain.valueobjects.ReferenceType;
import org.springframework.transaction.annotation.Transactional;

import java.math.BigDecimal;

public class ProviderReturnInventoryService
        implements
            ProviderReturnInventoryApi {

    private final WarehouseStockRepository stocks;
    private final StockMovementRepository movements;

    public ProviderReturnInventoryService(WarehouseStockRepository stocks,
            StockMovementRepository movements) {
        this.stocks = stocks;
        this.movements = movements;
    }

    @Override
    @Transactional
    public void deductStock(ProviderReturnStockCommand command) {
        mutate(command, true);
    }

    @Override
    @Transactional
    public void restoreStock(ProviderReturnStockCommand command) {
        mutate(command, false);
    }

    private void mutate(ProviderReturnStockCommand command, boolean deducting) {
        for (ProviderReturnStockCommand.Allocation allocation : command
                .allocations()) {
            WarehouseStock stock = deducting
                    ? stocks.findByWarehouseIdAndProductIdForUpdate(
                            allocation.warehouseId(), allocation.productId())
                            .orElseThrow(() -> new IllegalStateException(
                                    "Stock not found for warehouse="
                                            + allocation.warehouseId()
                                            + " product="
                                            + allocation.productId()))
                    : stocks.findOrCreateByWarehouseIdAndProductIdForUpdate(
                            allocation.warehouseId(), allocation.productId());

            BigDecimal previous = stock.getQuantity();
            if (deducting) {
                stock.removeStock(allocation.quantity());
            } else {
                stock.addStock(allocation.quantity());
            }
            stocks.save(stock);

            movements.save(StockMovement.createWithReference(
                    allocation.warehouseId(), allocation.productId(),
                    deducting
                            ? MovementType.PURCHASE_RETURN_EXIT
                            : MovementType.CANCEL_ENTRY,
                    allocation.quantity(), previous, stock.getQuantity(), null,
                    null, ReferenceType.PURCHASE_RETURN, command.returnId(),
                    command.returnNumber(),
                    deducting
                            ? "Purchase return: " + command.returnNumber()
                            : "Purchase return deleted: " + command.returnNumber()
                                    + " by " + command.userName()));
        }
    }
}
