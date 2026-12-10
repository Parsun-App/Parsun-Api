package com.parsun.parsun_api.platform.company.settings.domain.entity;

import java.util.Objects;
import java.util.UUID;

public class CompanySettings {

    private final UUID companyId;
    private boolean unitsEnabled;
    private boolean sellByLotEnabled;

    private CompanySettings(UUID companyId, boolean unitsEnabled,
            boolean sellByLotEnabled) {
        this.companyId = Objects.requireNonNull(companyId,
                "Company id is required");
        this.unitsEnabled = unitsEnabled;
        this.sellByLotEnabled = sellByLotEnabled;
    }

    public static CompanySettings defaults(UUID companyId) {
        return new CompanySettings(companyId, true, true);
    }

    public static CompanySettings reconstitute(UUID companyId,
            boolean unitsEnabled, boolean sellByLotEnabled) {
        return new CompanySettings(companyId, unitsEnabled,
                sellByLotEnabled);
    }

    public void update(boolean unitsEnabled, boolean sellByLotEnabled) {
        this.unitsEnabled = unitsEnabled;
        this.sellByLotEnabled = sellByLotEnabled;
    }

    public UUID companyId() {
        return companyId;
    }

    public boolean unitsEnabled() {
        return unitsEnabled;
    }

    public boolean sellByLotEnabled() {
        return sellByLotEnabled;
    }
}
