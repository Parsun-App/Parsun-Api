package com.parsun.parsun_api.platform.company.units.application.update.use_case;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;
import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;
import com.parsun.parsun_api.platform.company.units.application.dto.response.CompanyUnitsResponse;
import com.parsun.parsun_api.platform.company.units.application.ports.in.CompanyUnitSettingsQuery;
import com.parsun.parsun_api.platform.company.units.application.update.request.UpdateCompanyUnitsRequest;
import com.parsun.parsun_api.platform.company.units.domain.entity.CompanyUnitSettings;
import com.parsun.parsun_api.platform.company.units.domain.repository.CompanyUnitSettingsRepository;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;

@Service
public class UpdateCompanyUnitsUseCase {

    private final CompanyUnitSettingsRepository repository;
    private final CompanyUnitSettingsQuery query;

    public UpdateCompanyUnitsUseCase(
            CompanyUnitSettingsRepository repository,
            CompanyUnitSettingsQuery query) {
        this.repository = repository;
        this.query = query;
    }

    @Transactional
    @Audited(module = "platform", entityType = "COMPANY", action = "EDIT")
    public CompanyUnitsResponse execute(UpdateCompanyUnitsRequest request) {
        UnitPreset preset = UnitPreset.from(request.preset());
        Set<UnitOfMeasure> units = parseUnits(request.units());

        CompanyUnitSettings settings = repository.get();
        settings.update(preset, units);
        repository.save(settings);
        return query.get();
    }

    private Set<UnitOfMeasure> parseUnits(List<String> units) {
        if (units == null || units.isEmpty()) {
            return Set.of();
        }
        Set<UnitOfMeasure> parsed = new LinkedHashSet<>();
        for (String unit : units) {
            parsed.add(UnitOfMeasure.from(unit));
        }
        return parsed;
    }
}
