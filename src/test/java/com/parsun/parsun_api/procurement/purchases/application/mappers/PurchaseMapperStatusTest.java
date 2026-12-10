package com.parsun.parsun_api.procurement.purchases.application.mappers;

import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseNumber;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseStatus;
import org.junit.jupiter.api.Test;

import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

class PurchaseMapperStatusTest {

    @Test
    void should_expose_cancelled_when_fully_returned() {
        Purchase purchase = purchase("FULLY_RETURNED", PurchaseStatus.CONFIRMED);

        assertThat(PurchaseMapper.toListResponse(purchase).status())
                .isEqualTo("CANCELLED");
    }

    @Test
    void should_expose_partial_return_when_partially_returned() {
        Purchase purchase = purchase("PARTIAL_RETURN", PurchaseStatus.PAID);

        assertThat(PurchaseMapper.toListResponse(purchase).status())
                .isEqualTo("PARTIAL_RETURN");
    }

    @Test
    void should_expose_status_when_there_is_no_return() {
        Purchase purchase = purchase(null, PurchaseStatus.CONFIRMED);

        assertThat(PurchaseMapper.toListResponse(purchase).status())
                .isEqualTo("CONFIRMED");
    }

    private Purchase purchase(String returnStatus, PurchaseStatus status) {
        Purchase purchase = mock(Purchase.class);
        when(purchase.getId()).thenReturn(PurchaseId.generate());
        when(purchase.getPurchaseNumber())
                .thenReturn(new PurchaseNumber("PUR-2026-00001"));
        when(purchase.getLines()).thenReturn(List.of());
        when(purchase.getReturnStatus()).thenReturn(returnStatus);
        when(purchase.getStatus()).thenReturn(status);
        return purchase;
    }
}
