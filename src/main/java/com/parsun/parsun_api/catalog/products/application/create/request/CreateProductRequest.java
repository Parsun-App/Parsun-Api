package com.parsun.parsun_api.catalog.products.application.create.request;

import com.parsun.parsun_api.catalog.products.application.dto.request.ProductPriceRequest;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;

import jakarta.validation.Valid;
import jakarta.validation.constraints.DecimalMin;
import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

public record CreateProductRequest(
        @Size(max = 50, message = "Code cannot exceed 50 characters") String code,

        @NotBlank(message = "Name is required") @Size(max = 200, message = "Name cannot exceed 200 characters") String name,

        @Size(max = 500, message = "Description cannot exceed 500 characters") String description,

        @NotNull(message = "Category ID is required") UUID categoryId,

        @NotNull(message = "Composite flag is required") Boolean composite,

        @DecimalMin(value = "0.0", message = "Purchase price must be non-negative") BigDecimal purchasePrice,

        @Valid List<ComponentRequest> components,

        @Valid List<ProductPriceRequest> productPrices,

        UnitOfMeasure baseUnit,

        Boolean sellByLot,

        @Size(max = 20, message = "Lot type cannot exceed 20 characters") String lotType,

        Integer unitsPerLot,

        @DecimalMin(value = "0.0", message = "Tax rate must be non-negative") BigDecimal taxRate) {
    public CreateProductRequest(String code, String name, String description,
            UUID categoryId, Boolean composite, BigDecimal purchasePrice,
            List<ComponentRequest> components,
            List<ProductPriceRequest> productPrices) {
        this(code, name, description, categoryId, composite, purchasePrice,
                components, productPrices, UnitOfMeasure.UNIT, false, null,
                null, BigDecimal.ZERO);
    }

    public record ComponentRequest(
            @NotNull(message = "Component product ID is required") UUID componentProductId,

            @NotNull(message = "Component quantity is required") @DecimalMin(value = "0.0001", message = "Component quantity must be greater than zero") BigDecimal quantity) {
        public ComponentRequest(UUID componentProductId, int quantity) {
            this(componentProductId, BigDecimal.valueOf(quantity));
        }
    }
}
