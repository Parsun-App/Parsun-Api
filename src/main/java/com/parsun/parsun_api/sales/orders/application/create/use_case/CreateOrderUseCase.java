package com.parsun.parsun_api.sales.orders.application.create.use_case;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;

import com.parsun.parsun_api.sales.orders.application.ports.out.OrderActorGateway;
import com.parsun.parsun_api.sales.orders.application.ports.out.OrderCustomerGateway;
import com.parsun.parsun_api.sales.orders.application.ports.out.OrderInventoryGateway;
import com.parsun.parsun_api.sales.orders.application.ports.out.OrderProductCatalogGateway;
import com.parsun.parsun_api.sales.orders.application.create.request.CreateOrderRequest;
import com.parsun.parsun_api.sales.orders.application.dto.response.OrderDetailResponse;
import com.parsun.parsun_api.sales.orders.application.mappers.OrderMapper;
import com.parsun.parsun_api.sales.orders.domain.entity.Order;
import com.parsun.parsun_api.sales.orders.domain.entity.OrderLine;
import com.parsun.parsun_api.sales.orders.domain.entity.OrderLineAllocation;
import com.parsun.parsun_api.sales.orders.domain.repository.OrderRepository;
import com.parsun.parsun_api.sales.orders.domain.valueobjects.OrderNumber;
import jakarta.transaction.Transactional;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.List;
import java.util.UUID;
import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;

public class CreateOrderUseCase {

    private final OrderRepository orderRepository;
    private final OrderCustomerGateway customers;
    private final OrderProductCatalogGateway products;
    private final OrderActorGateway actors;
    private final OrderInventoryGateway inventory;

    private final ActivityNotificationRecorder activityNotifications;

    public CreateOrderUseCase(OrderRepository orderRepository,
            OrderCustomerGateway customers, OrderProductCatalogGateway products,
            OrderActorGateway actors, OrderInventoryGateway inventory,
            ActivityNotificationRecorder activityNotifications) {
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
        this.orderRepository = orderRepository;
        this.customers = customers;
        this.products = products;
        this.actors = actors;
        this.inventory = inventory;
    }

    @Transactional
    @Audited(module = "sales", entityType = "ORDER", action = "CREATE")
    public OrderDetailResponse execute(CreateOrderRequest request,
            UUID authenticatedUserId) {
        var customer = customers.findById(request.customerId())
                .orElseThrow(() -> new IllegalArgumentException(
                        "Customer not found: " + request.customerId()));

        var user = actors.findById(authenticatedUserId)
                .orElseThrow(() -> new IllegalArgumentException(
                        "User not found: " + authenticatedUserId));

        List<OrderLine> lines = buildOrderLines(request);

        int year = LocalDate.now().getYear();
        int sequence = orderRepository.getNextSequenceForYear(year);
        OrderNumber orderNumber = OrderNumber.of(year, sequence);

        Order order = Order.create(orderNumber, customer.id(),
                customer.legalName(), customer.rif(), user.id(), user.name(),
                request.notes(), lines);

        Order saved = orderRepository.save(order);
        activityNotifications.record(ActivityEvent.of("SALES_ORDERS",
                "CREATE", "ORDER", saved.getId().value(),
                saved.getOrderNumber().value(), authenticatedUserId));
        return OrderMapper.toDetailResponse(saved);
    }

    @Transactional
    public OrderDetailResponse executeCustomerDraft(
            CreateOrderRequest request) {
        var customer = customers.findById(request.customerId())
                .orElseThrow(() -> new IllegalArgumentException(
                        "Customer not found: " + request.customerId()));

        List<OrderLine> lines = buildOrderLines(request);

        int year = LocalDate.now().getYear();
        int sequence = orderRepository.getNextSequenceForYear(year);
        OrderNumber orderNumber = OrderNumber.of(year, sequence);

        Order order = Order.createCustomerDraft(orderNumber, customer.id(),
                customer.legalName(), customer.rif(), customer.id(),
                customer.legalName(), request.notes(), lines);

        return OrderMapper.toDetailResponse(orderRepository.save(order));
    }

    private List<OrderLine> buildOrderLines(CreateOrderRequest request) {
        return request.lines().stream().map(lineRequest -> {
            var product = products.findProduct(lineRequest.productId())
                    .orElseThrow(() -> new IllegalArgumentException(
                            "Product not found: " + lineRequest.productId()));

            List<OrderLineAllocation> allocations = applyStockAllocations(
                    lineRequest, product.id());

            java.math.BigDecimal baseQuantity = product.sellByLot()
                    && product.unitsPerLot() != null
                            ? lineRequest.quantity().multiply(java.math.BigDecimal
                                    .valueOf(product.unitsPerLot()))
                            : lineRequest.quantity();

            return OrderLine.create(product.id(), product.name(),
                    product.code(), product.categoryId(),
                    lineRequest.quantity(), lineRequest.unitPrice(),
                    product.sellByLot(), product.lotType(),
                    product.unitsPerLot(), baseQuantity, allocations);
        }).toList();
    }

    private List<OrderLineAllocation> applyStockAllocations(
            CreateOrderRequest.OrderLineRequest lineRequest, UUID productId) {
        List<OrderLineAllocation> allocations = new java.util.ArrayList<>();
        for (CreateOrderRequest.WarehouseAllocationRequest allocation : lineRequest
                .warehouseAllocations()) {
            inventory.reserve(List.of(new OrderInventoryGateway.Allocation(
                    allocation.warehouseId(), productId,
                    allocation.allocated())));

            allocations.add(OrderLineAllocation.create(allocation.warehouseId(),
                    allocation.allocated()));
        }
        return allocations;
    }
}
