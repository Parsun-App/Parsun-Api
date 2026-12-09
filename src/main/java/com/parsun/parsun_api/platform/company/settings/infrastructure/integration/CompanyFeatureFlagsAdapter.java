package com.parsun.parsun_api.platform.company.settings.infrastructure.integration;

import com.parsun.parsun_api.platform.company.settings.application.ports.in.CompanySettingsQuery;
import com.parsun.parsun_api.platform.company.units.application.ports.in.CompanyUnitSettingsQuery;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import org.springframework.stereotype.Component;

@Component
public class CompanyFeatureFlagsAdapter
        implements
            CompanyFeatureFlags {

    private final CompanySettingsQuery settingsQuery;
    private final CompanyUnitSettingsQuery unitsQuery;

    public CompanyFeatureFlagsAdapter(CompanySettingsQuery settingsQuery,
            CompanyUnitSettingsQuery unitsQuery) {
        this.settingsQuery = settingsQuery;
        this.unitsQuery = unitsQuery;
    }

    @Override
    public boolean unitsEnabled() {
        return settingsQuery.unitsEnabled();
    }

    @Override
    public boolean isUnitEnabled(UnitOfMeasure unit) {
        return unitsQuery.isEnabled(unit);
    }

    @Override
    public boolean sellByLotEnabled() {
        return settingsQuery.sellByLotEnabled();
    }
}
