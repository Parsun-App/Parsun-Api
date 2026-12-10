package com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.pdf;

import static org.assertj.core.api.Assertions.assertThat;

import com.parsun.parsun_api.inventory.warehouses.reporting.application.dto.response.MovementReportResponse;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.Test;

class MovementsPdfGeneratorTest {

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
        List<MovementReportResponse> items = List.of(
                movement("Producto A"), movement("Producto B"),
                movement("Producto C"));

        byte[] pdf = new MovementsPdfGenerator(new PdfBranding(), flags)
                .generatePdf(items);

        assertThat(pdf).isNotEmpty();
        assertThat(calls).hasValue(1);
    }

    private static MovementReportResponse movement(String product) {
        return new MovementReportResponse(UUID.randomUUID(), "Principal",
                product, "SKU-1", "ENTRY", BigDecimal.ONE, BigDecimal.ZERO,
                BigDecimal.ONE, "UNIT", null, LocalDateTime.now());
    }
}
