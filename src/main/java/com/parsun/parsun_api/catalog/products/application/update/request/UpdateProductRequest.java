package com.parsun.parsun_api.catalog.products.application.update.request;

import com.parsun.parsun_api.catalog.products.application.dto.request.ProductPriceRequest;

import jakarta.validation.Valid;
import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

public record UpdateProductRequest(
        @NotBlank(message = "Name is required") @Size(max = 200, message = "Name cannot exceed 200 characters") String name,

        @Size(max = 500, message = "Description cannot exceed 500 characters") String description,

        @NotNull(message = "Category ID is required") UUID categoryId,

        @DecimalMin(value = "0.0", message = "Purchase price must be non-negative") BigDecimal purchasePrice,

        Boolean composite,

        @Valid List<ComponentRequest> components,

        @Valid List<ProductPriceRequest> productPrices,

        Boolean active,

        BigDecimal taxRate,

        Boolean sellByLot,

        @Size(max = 20, message = "Lot type cannot exceed 20 characters") String lotType,

        Integer unitsPerLot) {
    public UpdateProductRequest(String name, String description,
            UUID categoryId, BigDecimal purchasePrice, Boolean composite,
            List<ComponentRequest> components,
            List<ProductPriceRequest> productPrices, Boolean active) {
        this(name, description, categoryId, purchasePrice, composite,
                components, productPrices, active, null, null, null, null);
    }

    public record ComponentRequest(
            @NotNull(message = "Component product ID is required") UUID componentProductId,

            @NotNull(message = "Component quantity is required") @DecimalMin(value = "0.0001", message = "Component quantity must be greater than zero") BigDecimal quantity) {
        public ComponentRequest(UUID componentProductId, int quantity) {
            this(componentProductId, BigDecimal.valueOf(quantity));
        }
    }
}
