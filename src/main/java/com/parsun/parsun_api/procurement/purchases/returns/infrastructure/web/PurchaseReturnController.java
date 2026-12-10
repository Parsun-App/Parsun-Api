package com.parsun.parsun_api.procurement.purchases.returns.infrastructure.web;

import com.parsun.parsun_api.procurement.purchases.returns.application.create.request.CreatePurchaseReturnRequest;
import com.parsun.parsun_api.procurement.purchases.returns.application.create.use_case.CreatePurchaseReturnUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.delete.use_case.DeletePurchaseReturnUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnListResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.get.use_case.GetPurchaseReturnByIdUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.list.use_case.ListPurchaseReturnsUseCase;
import com.parsun.parsun_api.shared.dto.PageResponse;
import jakarta.validation.Valid;
import org.springframework.format.annotation.DateTimeFormat;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.security.core.Authentication;
import org.springframework.web.bind.annotation.*;

import java.time.LocalDate;
import java.util.UUID;

@RestController
@RequestMapping("/api/purchase-returns")
public class PurchaseReturnController {

    private final CreatePurchaseReturnUseCase createUseCase;
    private final GetPurchaseReturnByIdUseCase getUseCase;
    private final ListPurchaseReturnsUseCase listUseCase;
    private final DeletePurchaseReturnUseCase deleteUseCase;

    public PurchaseReturnController(CreatePurchaseReturnUseCase createUseCase,
            GetPurchaseReturnByIdUseCase getUseCase,
            ListPurchaseReturnsUseCase listUseCase,
            DeletePurchaseReturnUseCase deleteUseCase) {
        this.createUseCase = createUseCase;
        this.getUseCase = getUseCase;
        this.listUseCase = listUseCase;
        this.deleteUseCase = deleteUseCase;
    }

    @PostMapping
    @PreAuthorize("hasAuthority('PURCHASES_CREATE')")
    public ResponseEntity<PurchaseReturnResponse> create(
            @Valid @RequestBody CreatePurchaseReturnRequest request,
            Authentication authentication) {
        UUID userId = UUID.fromString((String) authentication.getPrincipal());
        return ResponseEntity.status(HttpStatus.CREATED)
                .body(createUseCase.execute(request, userId, "User"));
    }

    @GetMapping
    @PreAuthorize("hasAuthority('PURCHASES_VIEW_LIST')")
    public ResponseEntity<PageResponse<PurchaseReturnListResponse>> getAll(
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateFrom,
            @RequestParam(required = false) @DateTimeFormat(iso = DateTimeFormat.ISO.DATE) LocalDate dateTo,
            @RequestParam(required = false) UUID supplierId,
            @RequestParam(required = false) UUID purchaseId,
            @RequestParam(required = false) String search,
            @RequestParam(required = false) String returnType,
            @RequestParam(defaultValue = "0") int page,
            @RequestParam(defaultValue = "10") int size,
            @RequestParam(defaultValue = "createdAt") String orderBy,
            @RequestParam(defaultValue = "desc") String orderDir) {
        return ResponseEntity.ok(listUseCase.executePage(dateFrom, dateTo,
                supplierId, purchaseId, search, returnType, page,
                Math.min(Math.max(size, 1), 100), orderBy, orderDir));
    }

    @GetMapping("/{id}")
    @PreAuthorize("hasAuthority('PURCHASES_VIEW_DETAIL')")
    public ResponseEntity<PurchaseReturnResponse> getById(
            @PathVariable UUID id) {
        return ResponseEntity.ok(getUseCase.execute(id));
    }

    @DeleteMapping("/{id}")
    @PreAuthorize("hasAuthority('PURCHASES_DELETE')")
    public ResponseEntity<Void> delete(@PathVariable UUID id,
            Authentication authentication) {
        UUID userId = UUID.fromString((String) authentication.getPrincipal());
        deleteUseCase.execute(id, userId, "User");
        return ResponseEntity.noContent().build();
    }
}
