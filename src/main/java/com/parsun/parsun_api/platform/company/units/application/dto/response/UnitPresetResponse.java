package com.parsun.parsun_api.platform.company.units.application.dto.response;

import java.util.List;

public record UnitPresetResponse(String code, String label, List<String> units) {
}
