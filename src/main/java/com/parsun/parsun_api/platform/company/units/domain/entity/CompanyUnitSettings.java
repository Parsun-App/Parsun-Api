package com.parsun.parsun_api.platform.company.units.domain.entity;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.domain.valueobjects.UnitPreset;

import java.util.Collection;
import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.Objects;
import java.util.Set;
import java.util.UUID;

public class CompanyUnitSettings {

    private final UUID companyId;
    private UnitPreset preset;
    private Set<UnitOfMeasure> enabledUnits;

    private CompanyUnitSettings(UUID companyId, UnitPreset preset,
            Collection<UnitOfMeasure> enabledUnits) {
        this.companyId = Objects.requireNonNull(companyId,
                "Company id is required");
        this.preset = Objects.requireNonNull(preset, "Preset is required");
        this.enabledUnits = normalize(enabledUnits);
    }

    public static CompanyUnitSettings defaults(UUID companyId) {
        return new CompanyUnitSettings(companyId, UnitPreset.RETAIL,
                UnitPreset.RETAIL.recommendedUnits());
    }

    public static CompanyUnitSettings reconstitute(UUID companyId,
            UnitPreset preset, Collection<UnitOfMeasure> enabledUnits) {
        return new CompanyUnitSettings(companyId, preset, enabledUnits);
    }

    public void update(UnitPreset preset, Collection<UnitOfMeasure> units) {
        this.preset = Objects.requireNonNull(preset, "Preset is required");
        Collection<UnitOfMeasure> effective = units == null || units.isEmpty()
                ? preset.recommendedUnits()
                : units;
        this.enabledUnits = normalize(effective);
    }

    private static Set<UnitOfMeasure> normalize(
            Collection<UnitOfMeasure> units) {
        Set<UnitOfMeasure> result = new LinkedHashSet<>();
        if (units != null) {
            result.addAll(units);
        }
        result.add(UnitOfMeasure.UNIT);
        return Collections.unmodifiableSet(result);
    }

    public UUID companyId() {
        return companyId;
    }

    public UnitPreset preset() {
        return preset;
    }

    public Set<UnitOfMeasure> enabledUnits() {
        return Set.copyOf(enabledUnits);
    }
}
