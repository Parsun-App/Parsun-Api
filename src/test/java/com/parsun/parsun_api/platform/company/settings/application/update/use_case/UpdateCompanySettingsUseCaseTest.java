package com.parsun.parsun_api.platform.company.settings.application.update.use_case;

import com.parsun.parsun_api.platform.company.settings.application.get.use_case.GetCompanySettingsUseCase;
import com.parsun.parsun_api.platform.company.settings.application.update.request.UpdateCompanySettingsRequest;
import com.parsun.parsun_api.platform.company.settings.application.update.use_case.UpdateCompanySettingsUseCase;
import com.parsun.parsun_api.platform.company.settings.domain.entity.CompanySettings;
import com.parsun.parsun_api.platform.company.settings.domain.repository.CompanySettingsRepository;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
@DisplayName("UpdateCompanySettingsUseCase")
class UpdateCompanySettingsUseCaseTest {

    @Mock
    private CompanySettingsRepository repository;

    private UpdateCompanySettingsUseCase useCase;

    private final UUID companyId = UUID.randomUUID();

    @BeforeEach
    void setUp() {
        GetCompanySettingsUseCase query = new GetCompanySettingsUseCase(
                repository);
        useCase = new UpdateCompanySettingsUseCase(repository, query);
    }

    @Test
    void saves_flags_and_returns_them() {
        CompanySettings settings = CompanySettings.defaults(companyId);
        when(repository.get()).thenReturn(settings);

        var response = useCase.execute(
                new UpdateCompanySettingsRequest(false, false));

        verify(repository).save(settings);
        assertThat(response.unitsEnabled()).isFalse();
        assertThat(response.sellByLotEnabled()).isFalse();
    }
}
