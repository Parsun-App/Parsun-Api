package com.parsun.parsun_api.catalog.products.application.ports.out;

import java.util.Set;
import java.util.UUID;

public interface ProductLowStockGateway {
    Set<UUID> lowStockProductIds(Set<UUID> productIds);

    Set<UUID> allLowStockProductIds();
}
