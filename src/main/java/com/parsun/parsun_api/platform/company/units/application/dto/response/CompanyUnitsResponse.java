package com.parsun.parsun_api.platform.company.units.application.dto.response;

import java.util.List;

public record CompanyUnitsResponse(String preset, List<String> enabledUnits,
        List<UnitOption> availableUnits) {

    public record UnitOption(String code, String label, String symbol,
            String kind, boolean allowsDecimals) {
    }
}
