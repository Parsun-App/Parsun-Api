package com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.services;

import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportData;
import com.parsun.parsun_api.procurement.purchases.reporting.application.dto.model.PurchaseInventoryReportFilter;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportPdfPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportQueryGateway;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.InjectMocks;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class GeneratePurchaseInventoryReportPdfUseCaseImplTest {

    @Mock
    private PurchaseInventoryReportQueryGateway query;

    @Mock
    private PurchaseInventoryReportPdfPort pdf;

    @InjectMocks
    private GeneratePurchaseInventoryReportPdfUseCaseImpl useCase;

    @Test
    void should_GeneratePdf_When_FilterProvided() {
        PurchaseInventoryReportFilter filter = new PurchaseInventoryReportFilter(
                null, null, null);
        PurchaseInventoryReportData data = new PurchaseInventoryReportData(
                java.util.List.of(), new PurchaseInventoryReportData.Totals(
                        java.math.BigDecimal.ZERO, java.math.BigDecimal.ZERO,
                        java.math.BigDecimal.ZERO, java.math.BigDecimal.ZERO,
                        java.math.BigDecimal.ZERO, java.math.BigDecimal.ZERO,
                        java.math.BigDecimal.ZERO));
        byte[] expected = new byte[]{1, 2, 3};

        when(query.find(filter)).thenReturn(data);
        when(pdf.generatePdf(data)).thenReturn(expected);

        assertArrayEquals(expected, useCase.execute(filter));
    }
}
