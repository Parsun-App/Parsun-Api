package com.parsun.parsun_api.platform.company.units.application.update.request;

import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.Size;

import java.util.List;

public record UpdateCompanyUnitsRequest(
        @NotBlank(message = "Unit preset is required") String preset,

        @Size(max = 40, message = "Too many units selected") List<String> units) {
}
