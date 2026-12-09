package com.parsun.parsun_api.platform.company.units.domain.repository;

import com.parsun.parsun_api.platform.company.units.domain.entity.CompanyUnitSettings;

public interface CompanyUnitSettingsRepository {
    CompanyUnitSettings get();
    void save(CompanyUnitSettings settings);
}
