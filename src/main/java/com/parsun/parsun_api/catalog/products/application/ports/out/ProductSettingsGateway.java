package com.parsun.parsun_api.catalog.products.application.ports.out;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;

public interface ProductSettingsGateway {
    boolean unitsEnabled();

    boolean isUnitEnabled(UnitOfMeasure unit);

    boolean sellByLotEnabled();
}
