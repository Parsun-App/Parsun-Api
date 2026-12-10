package com.parsun.parsun_api.inventory.warehouses.stock.infrastructure.web;

import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.request.UpdateProductMinimumStockRequest;
import com.parsun.parsun_api.inventory.warehouses.stock.application.minimum.use_case.UpdateProductMinimumStockUseCase;
import jakarta.validation.Valid;
import org.springframework.http.ResponseEntity;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.web.bind.annotation.*;

import java.util.UUID;

@RestController
@RequestMapping("/api/products/{productId}/stock/minimums")
public class ProductMinimumStockController {

    private final UpdateProductMinimumStockUseCase updateProductMinimumStockUseCase;

    public ProductMinimumStockController(
            UpdateProductMinimumStockUseCase updateProductMinimumStockUseCase) {
        this.updateProductMinimumStockUseCase = updateProductMinimumStockUseCase;
    }

    @PutMapping
    @PreAuthorize("hasAuthority('INVENTORY_WAREHOUSES_RECORD_ENTRY')")
    public ResponseEntity<Void> update(@PathVariable UUID productId,
            @Valid @RequestBody UpdateProductMinimumStockRequest request) {
        updateProductMinimumStockUseCase.execute(productId,
                request.items());
        return ResponseEntity.noContent().build();
    }
}
