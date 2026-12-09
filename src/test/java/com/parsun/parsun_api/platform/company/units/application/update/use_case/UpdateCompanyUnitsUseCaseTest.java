package com.parsun.parsun_api.platform.company.units.application.update.use_case;

import com.parsun.parsun_api.platform.company.units.application.get.use_case.GetCompanyUnitsUseCase;
import com.parsun.parsun_api.platform.company.units.application.update.request.UpdateCompanyUnitsRequest;
import com.parsun.parsun_api.platform.company.units.application.update.use_case.UpdateCompanyUnitsUseCase;
import com.parsun.parsun_api.platform.company.units.domain.entity.CompanyUnitSettings;
import com.parsun.parsun_api.platform.company.units.domain.repository.CompanyUnitSettingsRepository;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.util.List;
import java.util.UUID;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
@DisplayName("UpdateCompanyUnitsUseCase")
class UpdateCompanyUnitsUseCaseTest {

    @Mock
    private CompanyUnitSettingsRepository repository;

    private UpdateCompanyUnitsUseCase useCase;

    private final UUID companyId = UUID.randomUUID();

    @BeforeEach
    void setUp() {
        GetCompanyUnitsUseCase query = new GetCompanyUnitsUseCase(repository);
        useCase = new UpdateCompanyUnitsUseCase(repository, query);
    }

    @Test
    void saves_selected_units_and_returns_them() {
        CompanyUnitSettings settings = CompanyUnitSettings.defaults(companyId);
        when(repository.get()).thenReturn(settings);

        var response = useCase.execute(new UpdateCompanyUnitsRequest(
                "CONSTRUCTION", List.of("M2", "KG")));

        verify(repository).save(settings);
        assertThat(response.preset()).isEqualTo(UnitPreset.CONSTRUCTION.name());
        assertThat(response.enabledUnits()).contains(
                UnitOfMeasure.UNIT.name(), UnitOfMeasure.M2.name(),
                UnitOfMeasure.KG.name());
    }
}
