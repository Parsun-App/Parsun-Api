package com.parsun.parsun_api.platform.company.settings.application.update.request;

import jakarta.validation.constraints.NotNull;

public record UpdateCompanySettingsRequest(
        @NotNull(message = "Units enabled flag is required") Boolean unitsEnabled,

        @NotNull(message = "Sell by lot enabled flag is required") Boolean sellByLotEnabled) {
}
