package com.parsun.parsun_api.procurement.purchases.returns.domain.exceptions;

import java.util.UUID;

public class PurchaseReturnNotFoundException extends RuntimeException {

    public PurchaseReturnNotFoundException(UUID id) {
        super("Purchase return not found with id: " + id);
    }
}
