package com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.adapters;

import com.parsun.parsun_api.platform.company.domain.entity.Company;
import com.parsun.parsun_api.platform.company.settings.domain.entity.CompanySettings;
import com.parsun.parsun_api.platform.company.settings.domain.repository.CompanySettingsRepository;
import com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.entities.CompanySettingsEntity;
import com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.repositories.SpringDataCompanySettingsRepository;
import org.springframework.stereotype.Component;

import java.time.LocalDateTime;
import java.util.UUID;

@Component
public class JpaCompanySettingsRepository
        implements
            CompanySettingsRepository {

    private final SpringDataCompanySettingsRepository repository;

    public JpaCompanySettingsRepository(
            SpringDataCompanySettingsRepository repository) {
        this.repository = repository;
    }

    @Override
    public CompanySettings get() {
        UUID companyId = Company.INSTALLATION_ID;
        return repository.findById(companyId)
                .map(entity -> CompanySettings.reconstitute(companyId,
                        entity.isUnitsEnabled(),
                        entity.isSellByLotEnabled()))
                .orElseGet(() -> CompanySettings.defaults(companyId));
    }

    @Override
    public void save(CompanySettings settings) {
        CompanySettingsEntity entity = repository
                .findById(settings.companyId())
                .orElseGet(CompanySettingsEntity::new);
        entity.setCompanyId(settings.companyId());
        entity.setUnitsEnabled(settings.unitsEnabled());
        entity.setSellByLotEnabled(settings.sellByLotEnabled());
        entity.setUpdatedAt(LocalDateTime.now());
        repository.save(entity);
    }
}
