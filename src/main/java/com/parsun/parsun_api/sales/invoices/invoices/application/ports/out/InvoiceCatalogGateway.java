package com.parsun.parsun_api.sales.invoices.invoices.application.ports.out;
import java.util.Optional;
import java.util.UUID;
public interface InvoiceCatalogGateway {
    Optional<Product> findProduct(UUID productId);
    record Product(UUID id, String name, String code, String baseUnit,
            boolean sellByLot, String lotType, Integer unitsPerLot) {
    }
}