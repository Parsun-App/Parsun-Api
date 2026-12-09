package com.parsun.parsun_api.platform.company.units.domain.entity;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import java.util.List;
import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;

@DisplayName("CompanyUnitSettings")
class CompanyUnitSettingsTest {

    private final UUID companyId = UUID.randomUUID();

    @Test
    void defaults_to_retail_and_always_includes_unit() {
        CompanyUnitSettings settings = CompanyUnitSettings.defaults(companyId);

        assertThat(settings.preset()).isEqualTo(UnitPreset.RETAIL);
        assertThat(settings.enabledUnits()).contains(UnitOfMeasure.UNIT);
    }

    @Test
    void always_keeps_unit_when_updating() {
        CompanyUnitSettings settings = CompanyUnitSettings.defaults(companyId);

        settings.update(UnitPreset.CUSTOM,
                List.of(UnitOfMeasure.KG, UnitOfMeasure.L));

        assertThat(settings.enabledUnits()).containsExactlyInAnyOrder(
                UnitOfMeasure.UNIT, UnitOfMeasure.KG, UnitOfMeasure.L);
    }

    @Test
    void uses_preset_recommendations_when_units_are_empty() {
        CompanyUnitSettings settings = CompanyUnitSettings.defaults(companyId);

        settings.update(UnitPreset.CONSTRUCTION, List.of());

        assertThat(settings.preset()).isEqualTo(UnitPreset.CONSTRUCTION);
        assertThat(settings.enabledUnits()).containsExactlyInAnyOrderElementsOf(
                UnitPreset.CONSTRUCTION.recommendedUnits());
    }
}
