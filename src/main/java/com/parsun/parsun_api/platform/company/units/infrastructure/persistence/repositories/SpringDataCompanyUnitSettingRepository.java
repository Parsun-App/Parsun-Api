package com.parsun.parsun_api.platform.company.units.infrastructure.persistence.repositories;

import com.parsun.parsun_api.platform.company.units.infrastructure.persistence.entities.CompanyUnitSettingEntity;
import org.springframework.data.jpa.repository.JpaRepository;

import java.util.List;
import java.util.UUID;

public interface SpringDataCompanyUnitSettingRepository
        extends
            JpaRepository<CompanyUnitSettingEntity, UUID> {

    List<CompanyUnitSettingEntity> findByCompanyIdOrderBySortOrderAsc(
            UUID companyId);

    void deleteByCompanyId(UUID companyId);
}
