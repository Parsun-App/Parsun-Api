package com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.repositories;

import com.parsun.parsun_api.platform.company.settings.infrastructure.persistence.entities.CompanySettingsEntity;
import org.springframework.data.jpa.repository.JpaRepository;

import java.util.UUID;

public interface SpringDataCompanySettingsRepository
        extends
            JpaRepository<CompanySettingsEntity, UUID> {
}
