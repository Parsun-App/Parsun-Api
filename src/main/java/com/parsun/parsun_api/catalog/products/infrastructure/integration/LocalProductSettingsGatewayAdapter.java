package com.parsun.parsun_api.catalog.products.infrastructure.integration;

import com.parsun.parsun_api.catalog.products.application.ports.out.ProductSettingsGateway;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import org.springframework.stereotype.Component;

@Component
public class LocalProductSettingsGatewayAdapter
        implements
            ProductSettingsGateway {

    private final CompanyFeatureFlags flags;

    public LocalProductSettingsGatewayAdapter(CompanyFeatureFlags flags) {
        this.flags = flags;
    }

    @Override
    public boolean unitsEnabled() {
        return flags.unitsEnabled();
    }

    @Override
    public boolean isUnitEnabled(UnitOfMeasure unit) {
        return flags.isUnitEnabled(unit);
    }

    @Override
    public boolean sellByLotEnabled() {
        return flags.sellByLotEnabled();
    }
}
