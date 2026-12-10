package com.parsun.parsun_api.platform.company.units.infrastructure.persistence.adapters;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;
import com.parsun.parsun_api.platform.company.domain.entity.Company;
import com.parsun.parsun_api.platform.company.units.domain.entity.CompanyUnitSettings;
import com.parsun.parsun_api.platform.company.units.domain.repository.CompanyUnitSettingsRepository;
import com.parsun.parsun_api.platform.company.units.infrastructure.persistence.entities.CompanyUnitSettingEntity;
import com.parsun.parsun_api.platform.company.units.infrastructure.persistence.repositories.SpringDataCompanyUnitSettingRepository;
import org.springframework.stereotype.Component;

import java.util.Comparator;
import java.util.List;
import java.util.UUID;

@Component
public class JpaCompanyUnitSettingsRepository
        implements
            CompanyUnitSettingsRepository {

    private final SpringDataCompanyUnitSettingRepository repository;

    public JpaCompanyUnitSettingsRepository(
            SpringDataCompanyUnitSettingRepository repository) {
        this.repository = repository;
    }

    @Override
    public CompanyUnitSettings get() {
        UUID companyId = Company.INSTALLATION_ID;
        List<CompanyUnitSettingEntity> rows = repository
                .findByCompanyIdOrderBySortOrderAsc(companyId);
        if (rows.isEmpty()) {
            return CompanyUnitSettings.defaults(companyId);
        }
        UnitPreset preset = UnitPreset.fromOrNull(rows.get(0).getPreset());
        List<UnitOfMeasure> units = rows.stream()
                .filter(CompanyUnitSettingEntity::isEnabled)
                .map(row -> UnitOfMeasure.fromOrNull(row.getUnitCode()))
                .filter(unit -> unit != null).toList();
        return CompanyUnitSettings.reconstitute(companyId,
                preset != null ? preset : UnitPreset.CUSTOM, units);
    }

    @Override
    public void save(CompanyUnitSettings settings) {
        repository.deleteByCompanyId(settings.companyId());
        List<CompanyUnitSettingEntity> rows = settings.enabledUnits().stream()
                .sorted(Comparator.comparingInt(Enum::ordinal))
                .map(unit -> toEntity(settings, unit)).toList();
        repository.saveAll(rows);
    }

    private CompanyUnitSettingEntity toEntity(CompanyUnitSettings settings,
            UnitOfMeasure unit) {
        CompanyUnitSettingEntity entity = new CompanyUnitSettingEntity();
        entity.setId(UUID.randomUUID());
        entity.setCompanyId(settings.companyId());
        entity.setPreset(settings.preset().name());
        entity.setUnitCode(unit.name());
        entity.setEnabled(true);
        entity.setSortOrder(unit.ordinal());
        return entity;
    }
}
