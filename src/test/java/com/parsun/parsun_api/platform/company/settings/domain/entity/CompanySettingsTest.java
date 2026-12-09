package com.parsun.parsun_api.platform.company.settings.domain.entity;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;

@DisplayName("CompanySettings")
class CompanySettingsTest {

    private final UUID companyId = UUID.randomUUID();

    @Test
    void defaults_enable_units_and_lot() {
        CompanySettings settings = CompanySettings.defaults(companyId);

        assertThat(settings.unitsEnabled()).isTrue();
        assertThat(settings.sellByLotEnabled()).isTrue();
    }

    @Test
    void update_changes_both_flags() {
        CompanySettings settings = CompanySettings.defaults(companyId);

        settings.update(false, false);

        assertThat(settings.unitsEnabled()).isFalse();
        assertThat(settings.sellByLotEnabled()).isFalse();
    }

    @Test
    void reconstitute_restores_flags() {
        CompanySettings settings = CompanySettings.reconstitute(companyId,
                false, true);

        assertThat(settings.companyId()).isEqualTo(companyId);
        assertThat(settings.unitsEnabled()).isFalse();
        assertThat(settings.sellByLotEnabled()).isTrue();
    }
}
