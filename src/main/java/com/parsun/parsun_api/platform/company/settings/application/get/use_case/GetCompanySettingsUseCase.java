package com.parsun.parsun_api.platform.company.settings.application.get.use_case;

import com.parsun.parsun_api.platform.company.settings.application.dto.response.CompanySettingsResponse;
import com.parsun.parsun_api.platform.company.settings.application.ports.in.CompanySettingsQuery;
import com.parsun.parsun_api.platform.company.settings.domain.entity.CompanySettings;
import com.parsun.parsun_api.platform.company.settings.domain.repository.CompanySettingsRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

@Service
public class GetCompanySettingsUseCase implements CompanySettingsQuery {

    private final CompanySettingsRepository repository;

    public GetCompanySettingsUseCase(
            CompanySettingsRepository repository) {
        this.repository = repository;
    }

    @Override
    @Transactional(readOnly = true)
    public CompanySettingsResponse get() {
        CompanySettings settings = repository.get();
        return new CompanySettingsResponse(settings.unitsEnabled(),
                settings.sellByLotEnabled());
    }

    @Override
    @Transactional(readOnly = true)
    public boolean unitsEnabled() {
        return repository.get().unitsEnabled();
    }

    @Override
    @Transactional(readOnly = true)
    public boolean sellByLotEnabled() {
        return repository.get().sellByLotEnabled();
    }
}
