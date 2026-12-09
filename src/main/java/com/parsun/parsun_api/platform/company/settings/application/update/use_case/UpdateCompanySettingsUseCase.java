package com.parsun.parsun_api.platform.company.settings.application.update.use_case;

import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;
import com.parsun.parsun_api.platform.company.settings.application.dto.response.CompanySettingsResponse;
import com.parsun.parsun_api.platform.company.settings.application.ports.in.CompanySettingsQuery;
import com.parsun.parsun_api.platform.company.settings.application.update.request.UpdateCompanySettingsRequest;
import com.parsun.parsun_api.platform.company.settings.domain.entity.CompanySettings;
import com.parsun.parsun_api.platform.company.settings.domain.repository.CompanySettingsRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

@Service
public class UpdateCompanySettingsUseCase {

    private final CompanySettingsRepository repository;
    private final CompanySettingsQuery query;

    public UpdateCompanySettingsUseCase(
            CompanySettingsRepository repository,
            CompanySettingsQuery query) {
        this.repository = repository;
        this.query = query;
    }

    @Transactional
    @Audited(module = "platform", entityType = "COMPANY", action = "EDIT")
    public CompanySettingsResponse execute(
            UpdateCompanySettingsRequest request) {
        CompanySettings settings = repository.get();
        settings.update(request.unitsEnabled(), request.sellByLotEnabled());
        repository.save(settings);
        return query.get();
    }
}
