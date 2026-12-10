package com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.pdf;

import static org.assertj.core.api.Assertions.assertThat;

import com.parsun.parsun_api.inventory.warehouses.reporting.application.dto.response.StockReportResponse;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import java.math.BigDecimal;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;

class StockPdfGeneratorTest {

    @Test
    void readsUnitsFlagOncePerReport() {
        AtomicInteger calls = new AtomicInteger();
        CompanyFeatureFlags flags = new CompanyFeatureFlags() {
            @Override
            public boolean unitsEnabled() {
                return calls.incrementAndGet() == 1;
            }

            @Override
            public boolean isUnitEnabled(UnitOfMeasure unit) {
                return true;
            }

            @Override
            public boolean sellByLotEnabled() {
                return true;
            }
        };
        List<StockReportResponse> items = List.of(
                stock("Producto A"), stock("Producto B"), stock("Producto C"));

        byte[] pdf = new StockPdfGenerator(new PdfBranding(), flags)
                .generatePdf(items);

        assertThat(pdf).isNotEmpty();
        assertThat(calls).hasValue(1);
    }

    private static StockReportResponse stock(String product) {
        return new StockReportResponse("Principal", product, "SKU-1",
                "General", BigDecimal.ONE, "UNIT", "IN_STOCK");
    }
}
