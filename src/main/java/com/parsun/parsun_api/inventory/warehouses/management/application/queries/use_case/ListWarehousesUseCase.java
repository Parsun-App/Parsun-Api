package com.parsun.parsun_api.inventory.warehouses.management.application.queries.use_case;

import com.parsun.parsun_api.shared.dto.PageResponse;
import com.parsun.parsun_api.inventory.warehouses.management.application.dto.response.WarehouseListResponse;
import com.parsun.parsun_api.inventory.warehouses.management.application.dto.response.WarehouseOptionResponse;
import com.parsun.parsun_api.inventory.warehouses.management.domain.entity.Warehouse;
import com.parsun.parsun_api.inventory.warehouses.management.domain.repository.WarehouseRepository;

import java.util.Set;
import java.util.UUID;
import com.parsun.parsun_api.shared.domain.valueobjects.DocumentAction;
import com.parsun.parsun_api.shared.dto.PageResponses;

public class ListWarehousesUseCase {

    private final WarehouseRepository warehouseRepository;

    public ListWarehousesUseCase(WarehouseRepository warehouseRepository) {
        this.warehouseRepository = warehouseRepository;
    }

    public PageResponse<WarehouseListResponse> execute(String search,
            Boolean active, int page, int size, String orderBy,
            String orderDir) {
        PageResponse<Warehouse> result = warehouseRepository.findAllWithFilters(
                search, active, page, size, orderBy, orderDir);

        Set<UUID> idsWithRecords = warehouseRepository
                .findIdsWithAssociatedRecords(result.content().stream()
                        .map(Warehouse::getId)
                        .collect(java.util.stream.Collectors.toSet()));

        return new PageResponse<>(
                result.content().stream()
                        .map(w -> WarehouseListResponse.from(w,
                                !idsWithRecords.contains(w.getId())))
                        .toList(),
                result.totalElements(), result.totalPages(), result.size(),
                result.number(), result.first(), result.last(), result.empty());
    }

    public PageResponse<WarehouseListResponse> execute(String search, Boolean active, int page, int size, String orderBy, String orderDir, DocumentAction action) {
        if (action != DocumentAction.DELETE) return execute(search, active, page, size, orderBy, orderDir);
        var all = execute(search, active, 0, Integer.MAX_VALUE, orderBy, orderDir);
        return PageResponses.filterAndPage(all.content(), WarehouseListResponse::deletable, page, size);
    }

    public java.util.List<WarehouseOptionResponse> executeOptions(
            Boolean active) {
        return warehouseRepository.findOptions(active).stream()
                .map(option -> new WarehouseOptionResponse(
                        option.id().toString(), option.name()))
                .toList();
    }
}
