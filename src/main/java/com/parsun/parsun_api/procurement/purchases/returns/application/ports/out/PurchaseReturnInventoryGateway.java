package com.parsun.parsun_api.procurement.purchases.returns.application.ports.out;

import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

public interface PurchaseReturnInventoryGateway {

    void deductStock(Command command);

    void restoreStock(Command command);

    record Command(UUID returnId, String returnNumber, String userName,
            List<Allocation> allocations) {
        public Command {
            allocations = List.copyOf(allocations);
        }

        public static Command from(PurchaseReturn purchaseReturn,
                String userName) {
            List<Allocation> allocations = purchaseReturn.getLines().stream()
                    .flatMap(line -> line.getAllocations().stream()
                            .map(allocation -> new Allocation(
                                    allocation.getWarehouseId(),
                                    line.getProductId(),
                                    allocation.getAllocated())))
                    .filter(allocation -> allocation.quantity().signum() > 0)
                    .toList();
            return new Command(purchaseReturn.getId().value(),
                    purchaseReturn.getReturnNumber().value(), userName,
                    allocations);
        }
    }

    record Allocation(UUID warehouseId, UUID productId, BigDecimal quantity) {
    }
}
