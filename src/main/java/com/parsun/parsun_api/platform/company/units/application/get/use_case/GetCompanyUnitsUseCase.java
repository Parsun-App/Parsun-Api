package com.parsun.parsun_api.platform.company.units.application.get.use_case;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;
import com.parsun.parsun_api.platform.company.units.application.dto.response.CompanyUnitsResponse;
import com.parsun.parsun_api.platform.company.units.application.dto.response.CompanyUnitsResponse.UnitOption;
import com.parsun.parsun_api.platform.company.units.application.dto.response.UnitPresetResponse;
import com.parsun.parsun_api.platform.company.units.application.ports.in.CompanyUnitSettingsQuery;
import com.parsun.parsun_api.platform.company.units.domain.entity.CompanyUnitSettings;
import com.parsun.parsun_api.platform.company.units.domain.repository.CompanyUnitSettingsRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.Set;

@Service
public class GetCompanyUnitsUseCase implements CompanyUnitSettingsQuery {

    private final CompanyUnitSettingsRepository repository;

    public GetCompanyUnitsUseCase(
            CompanyUnitSettingsRepository repository) {
        this.repository = repository;
    }

    @Override
    @Transactional(readOnly = true)
    public CompanyUnitsResponse get() {
        CompanyUnitSettings settings = repository.get();
        List<UnitOption> available = Arrays.stream(UnitOfMeasure.values())
                .sorted(Comparator.comparingInt(Enum::ordinal))
                .map(unit -> new UnitOption(unit.name(), unit.label(),
                        unit.symbol(), unit.kind().name(),
                        unit.allowsDecimals()))
                .toList();
        List<String> enabled = settings.enabledUnits().stream()
                .sorted(Comparator.comparingInt(Enum::ordinal))
                .map(Enum::name).toList();
        return new CompanyUnitsResponse(settings.preset().name(), enabled,
                available);
    }

    @Override
    @Transactional(readOnly = true)
    public List<UnitPresetResponse> presets() {
        return Arrays.stream(UnitPreset.values())
                .map(preset -> new UnitPresetResponse(preset.name(),
                        preset.label(),
                        preset.recommendedUnits().stream().map(Enum::name)
                                .toList()))
                .toList();
    }

    @Override
    @Transactional(readOnly = true)
    public Set<UnitOfMeasure> enabledUnits() {
        return repository.get().enabledUnits();
    }

    @Override
    @Transactional(readOnly = true)
    public boolean isEnabled(UnitOfMeasure unit) {
        return unit != null && enabledUnits().contains(unit);
    }
}
