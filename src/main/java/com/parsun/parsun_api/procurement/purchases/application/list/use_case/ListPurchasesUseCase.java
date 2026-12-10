package com.parsun.parsun_api.procurement.purchases.application.list.use_case;

import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseListResponse;
import com.parsun.parsun_api.procurement.purchases.application.mappers.PurchaseMapper;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;

import com.parsun.parsun_api.shared.domain.valueobjects.DocumentAction;
import com.parsun.parsun_api.shared.dto.PageResponse;
import com.parsun.parsun_api.shared.dto.PageResponses;

import java.time.LocalDate;
import java.util.Collection;
import java.util.List;
import java.util.UUID;

public class ListPurchasesUseCase {

    private static final List<String> DRAFT_STATUSES = List.of("DRAFT");
    private static final List<String> ALL_STATUSES = List.of("DRAFT",
            "MANUFACTURING", "SENT", "RECEIVING", "CONFIRMED", "PAID",
            "PARTIALLY_PAID", "OVERDUE", "CANCELLED", "PARTIAL_RETURN",
            "FULLY_RETURNED");
    private static final List<String> DEFAULT_STATUSES = ALL_STATUSES.stream()
            .filter(status -> !"CONFIRMED".equals(status)).toList();
    private static final List<String> CANCELLABLE_STATUSES = List.of("DRAFT",
            "MANUFACTURING", "SENT", "RECEIVING", "CONFIRMED",
            "PARTIALLY_PAID");

    private final PurchaseRepository purchaseRepository;

    public ListPurchasesUseCase(PurchaseRepository purchaseRepository) {
        this.purchaseRepository = purchaseRepository;
    }

    public List<PurchaseListResponse> execute(LocalDate fromDate,
            LocalDate toDate, UUID supplierId, String status, UUID productId,
            UUID categoryId, String orderBy, String orderDir) {
        return query(fromDate, toDate, supplierId, statuses(status), productId,
                categoryId, orderBy, orderDir);
    }

    public List<PurchaseListResponse> execute(LocalDate fromDate,
            LocalDate toDate, UUID supplierId, String status, UUID productId,
            UUID categoryId, String orderBy, String orderDir,
            DocumentAction action) {
        if (action == null)
            return execute(fromDate, toDate, supplierId, status, productId,
                    categoryId, orderBy, orderDir);
        var eligibleStatuses = switch (action) {
            case EDIT, CONFIRM, DELETE -> DRAFT_STATUSES;
            case CANCEL -> CANCELLABLE_STATUSES;
            default -> throw new IllegalArgumentException(
                    "Unsupported purchase action: " + action);
        };
        if (status != null && !status.isBlank() && !"ALL".equals(status)) {
            boolean anyEligible = java.util.Arrays
                    .stream(status.split(",")).map(String::trim)
                    .filter(value -> !value.isBlank())
                    .anyMatch(eligibleStatuses::contains);
            if (!anyEligible) {
                return List.of();
            }
        }
        return query(fromDate, toDate, supplierId, eligibleStatuses, productId,
                categoryId, orderBy, orderDir);
    }

    public PageResponse<PurchaseListResponse> executePage(LocalDate fromDate,
            LocalDate toDate, UUID supplierId, String status, UUID productId,
            UUID categoryId, String search, int page, int size, String orderBy,
            String orderDir, DocumentAction action) {
        if (action != null) {
            List<PurchaseListResponse> all = execute(fromDate, toDate,
                    supplierId, status, productId, categoryId, orderBy,
                    orderDir, action).stream()
                    .filter(purchase -> matchesSearch(search,
                            purchase.purchaseNumber(),
                            purchase.supplierName()))
                    .toList();
            return PageResponses.page(all, page, size);
        }
        PageResponse<Purchase> purchases = purchaseRepository
                .findPageWithFilters(fromDate, toDate, supplierId,
                        statuses(status), search, productId, categoryId, page,
                        size, orderBy, orderDir);
        List<PurchaseListResponse> content = purchases.content().stream()
                .map(PurchaseMapper::toListResponse).toList();
        return new PageResponse<>(content, purchases.totalElements(),
                purchases.totalPages(), purchases.size(), purchases.number(),
                purchases.first(), purchases.last(), content.isEmpty());
    }

    private static boolean matchesSearch(String search, String... values) {
        if (search == null || search.isBlank())
            return true;
        String term = search.trim().toLowerCase();
        return java.util.Arrays.stream(values)
                .filter(java.util.Objects::nonNull)
                .anyMatch(value -> value.toLowerCase().contains(term));
    }

    private List<PurchaseListResponse> query(LocalDate fromDate,
            LocalDate toDate, UUID supplierId, Collection<String> statuses,
            UUID productId, UUID categoryId, String orderBy, String orderDir) {
        return purchaseRepository
                .findAllWithFilters(fromDate, toDate, supplierId, statuses,
                        productId, categoryId, orderBy, orderDir)
                .stream().map(PurchaseMapper::toListResponse).toList();
    }

    private Collection<String> statuses(String status) {
        if (status == null || status.isBlank())
            return DEFAULT_STATUSES;
        List<String> requested = java.util.Arrays
                .stream(status.split(",")).map(String::trim)
                .filter(value -> !value.isBlank()).distinct().toList();
        if (requested.contains("ALL"))
            return ALL_STATUSES;
        List<String> valid = requested.stream()
                .filter(ALL_STATUSES::contains).toList();
        return valid.isEmpty() ? DEFAULT_STATUSES : valid;
    }

}
