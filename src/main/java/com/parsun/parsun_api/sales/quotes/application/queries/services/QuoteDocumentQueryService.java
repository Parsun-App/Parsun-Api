package com.parsun.parsun_api.sales.quotes.application.queries.services;

import com.parsun.parsun_api.sales.quotes.application.ports.in.QuoteDocumentQuery;
import com.parsun.parsun_api.sales.quotes.application.ports.in.QuoteDocumentSnapshot;
import com.parsun.parsun_api.sales.quotes.application.ports.in.QuoteDocumentRow;
import com.parsun.parsun_api.sales.quotes.application.ports.in.QuoteDocumentFilter;
import com.parsun.parsun_api.sales.quotes.application.mappers.QuoteMapper;
import com.parsun.parsun_api.sales.quotes.application.list.use_case.GetQuotesUseCase;
import com.parsun.parsun_api.sales.quotes.domain.repository.QuoteRepository;
import com.parsun.parsun_api.sales.quotes.domain.exceptions.QuoteNotFoundException;

import java.util.List;
import java.util.UUID;

public class QuoteDocumentQueryService implements QuoteDocumentQuery {
    private final QuoteRepository repository;
    private final GetQuotesUseCase listQuery;
    public QuoteDocumentQueryService(QuoteRepository repository,
            GetQuotesUseCase listQuery) {
        this.repository = repository;
        this.listQuery = listQuery;
    }
    public QuoteDocumentSnapshot find(UUID id) {
        var entity = repository.findById(id)
                .orElseThrow(() -> new QuoteNotFoundException(id));
        var data = QuoteMapper.toDetailResponse(entity);
        return new QuoteDocumentSnapshot(data.id(), data.quoteNumber(),
                data.customerName(), data.customerRif(), data.status(),
                data.notes(), data.cancelledReason(), data.createdAt(),
                data.subtotal(),
                data.lines().stream()
                        .map(line -> new QuoteDocumentSnapshot.Line(
                                line.productCode(), line.productName(),
                                line.quantity(), line.unitPrice(),
                                line.lineTotal(), line.sellByLot(),
                                line.lotType(), line.unitsPerLot(),
                                line.baseQuantity()))
                        .toList());
    }
    public List<QuoteDocumentRow> findAll(QuoteDocumentFilter filter) {
        return listQuery.execute(filter.dateFrom(), filter.dateTo(),
                filter.customerId(), filter.status(), filter.productId(),
                filter.categoryId(), "createdAt", "desc").stream()
                .map(data -> new QuoteDocumentRow(data.id(), data.quoteNumber(),
                        data.customerName(), data.status(), data.subtotal(),
                        data.createdAt()))
                .toList();
    }
}