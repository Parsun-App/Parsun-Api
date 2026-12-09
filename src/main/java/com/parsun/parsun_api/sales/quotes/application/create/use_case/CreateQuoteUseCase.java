package com.parsun.parsun_api.sales.quotes.application.create.use_case;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;

import com.parsun.parsun_api.sales.quotes.application.ports.out.ActorIdentityGateway;
import com.parsun.parsun_api.sales.quotes.application.ports.out.QuoteCustomerGateway;
import com.parsun.parsun_api.sales.quotes.application.ports.out.QuoteProductCatalogGateway;
import com.parsun.parsun_api.sales.quotes.application.ports.out.QuoteWarehouseGateway;
import com.parsun.parsun_api.sales.quotes.application.create.request.CreateQuoteRequest;
import com.parsun.parsun_api.sales.quotes.application.dto.response.QuoteDetailResponse;
import com.parsun.parsun_api.sales.quotes.application.mappers.QuoteMapper;
import com.parsun.parsun_api.sales.quotes.domain.entity.Quote;
import com.parsun.parsun_api.sales.quotes.domain.entity.QuoteAllocation;
import com.parsun.parsun_api.sales.quotes.domain.entity.QuoteLine;
import com.parsun.parsun_api.sales.quotes.domain.repository.QuoteRepository;
import com.parsun.parsun_api.sales.quotes.domain.valueobjects.QuoteNumber;
import jakarta.transaction.Transactional;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.List;
import java.util.UUID;
import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;

public class CreateQuoteUseCase {
    private final QuoteRepository quoteRepository;
    private final QuoteCustomerGateway customers;
    private final ActorIdentityGateway actors;
    private final QuoteProductCatalogGateway products;
    private final QuoteWarehouseGateway warehouses;

    private final ActivityNotificationRecorder activityNotifications;

    public CreateQuoteUseCase(QuoteRepository quoteRepository,
            QuoteCustomerGateway customers, ActorIdentityGateway actors,
            QuoteProductCatalogGateway products,
            QuoteWarehouseGateway warehouses,
            ActivityNotificationRecorder activityNotifications) {
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
        this.quoteRepository = quoteRepository;
        this.customers = customers;
        this.actors = actors;
        this.products = products;
        this.warehouses = warehouses;
    }

    @Transactional
    @Audited(module = "sales", entityType = "QUOTE", action = "CREATE")
    public QuoteDetailResponse execute(CreateQuoteRequest request,
            UUID authenticatedUserId) {
        QuoteCustomerGateway.Customer customer = customers
                .findById(request.customerId())
                .orElseThrow(() -> new IllegalArgumentException(
                        "Customer not found: " + request.customerId()));
        ActorIdentityGateway.Actor actor = actors.findActor(authenticatedUserId)
                .orElse(null);
        UUID createdById = actor == null ? authenticatedUserId : actor.id();
        String createdByName = actor == null
                ? customer.legalName()
                : actor.name();
        List<QuoteLine> lines = buildLines(request);

        int year = LocalDate.now().getYear();
        QuoteNumber quoteNumber = QuoteNumber.of(year,
                quoteRepository.getNextSequenceForYear(year));
        Quote quote = Quote.create(quoteNumber, customer.id(),
                customer.legalName(), customer.rif(), createdById,
                createdByName, request.expiryDate(), request.notes(), lines);
        var saved = quoteRepository.save(quote);
        activityNotifications.record(ActivityEvent.of("SALES_QUOTES",
                "CREATE", "QUOTE", saved.getId(),
                saved.getQuoteNumber().value(), authenticatedUserId));
        return QuoteMapper.toDetailResponse(saved);
    }

    @Transactional
    public QuoteDetailResponse executeCustomerDraft(
            CreateQuoteRequest request) {
        QuoteCustomerGateway.Customer customer = customers
                .findById(request.customerId())
                .orElseThrow(() -> new IllegalArgumentException(
                        "Customer not found: " + request.customerId()));
        List<QuoteLine> lines = buildLines(request, false);

        int year = LocalDate.now().getYear();
        QuoteNumber quoteNumber = QuoteNumber.of(year,
                quoteRepository.getNextSequenceForYear(year));
        Quote quote = Quote.createFromPortal(quoteNumber, customer.id(),
                customer.legalName(), customer.rif(), customer.id(),
                customer.legalName(), request.expiryDate(), request.notes(),
                lines);
        return QuoteMapper.toDetailResponse(quoteRepository.save(quote));
    }

    private List<QuoteLine> buildLines(CreateQuoteRequest request) {
        return buildLines(request, true);
    }

    private List<QuoteLine> buildLines(CreateQuoteRequest request,
            boolean requireAllocations) {
        return request.lines().stream().map(lineRequest -> {
            QuoteProductCatalogGateway.ProductReference product = products
                    .findProduct(lineRequest.productId())
                    .orElseThrow(() -> new IllegalArgumentException(
                            "Product not found: " + lineRequest.productId()));
            QuoteLine line = new QuoteLine(product.id(), product.name(),
                    product.code(), product.categoryId(),
                    lineRequest.quantity(), lineRequest.unitPrice());
            line.applyLot(product.sellByLot(), product.lotType(),
                    product.unitsPerLot(),
                    product.sellByLot() && product.unitsPerLot() != null
                            ? lineRequest.quantity()
                                    .multiply(BigDecimal
                                            .valueOf(product.unitsPerLot()))
                            : lineRequest.quantity());
            List<CreateQuoteRequest.WarehouseAllocationRequest> allocationRequests = lineRequest
                    .warehouseAllocations() == null
                            ? List.of()
                            : lineRequest.warehouseAllocations();
            if (requireAllocations && allocationRequests.isEmpty()) {
                throw new IllegalArgumentException(
                        "At least one warehouse allocation is required for product "
                                + product.code());
            }
            BigDecimal allocatedTotal = BigDecimal.ZERO;
            for (CreateQuoteRequest.WarehouseAllocationRequest allocationRequest : allocationRequests) {
                String warehouseName = warehouses
                        .findById(allocationRequest.warehouseId())
                        .map(QuoteWarehouseGateway.Warehouse::name)
                        .orElseThrow(() -> new IllegalArgumentException(
                                "Warehouse not found: "
                                        + allocationRequest.warehouseId()));
                line.addAllocation(new QuoteAllocation(product.id(),
                        allocationRequest.warehouseId(), warehouseName,
                        allocationRequest.allocatedQuantity()));
                allocatedTotal = allocatedTotal
                        .add(allocationRequest.allocatedQuantity());
            }
            if (requireAllocations
                    && allocatedTotal.compareTo(lineRequest.quantity()) != 0) {
                throw new IllegalArgumentException(
                        "Allocated quantity must equal line quantity for product "
                                + product.code());
            }
            return line;
        }).toList();
    }
}
