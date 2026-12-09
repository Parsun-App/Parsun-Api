package com.parsun.parsun_api.shared.domain.services;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;

public interface CompanyFeatureFlags {
    boolean unitsEnabled();

    boolean isUnitEnabled(UnitOfMeasure unit);

    boolean sellByLotEnabled();

    static CompanyFeatureFlags allEnabled() {
        return new CompanyFeatureFlags() {
            @Override
            public boolean unitsEnabled() {
                return true;
            }

            @Override
            public boolean isUnitEnabled(UnitOfMeasure unit) {
                return unit != null;
            }

            @Override
            public boolean sellByLotEnabled() {
                return true;
            }
        };
    }
}
