package com.parsun.parsun_api.platform.company.units.infrastructure.web;

import com.parsun.parsun_api.platform.company.units.application.dto.response.CompanyUnitsResponse;
import com.parsun.parsun_api.platform.company.units.application.dto.response.UnitPresetResponse;
import com.parsun.parsun_api.platform.company.units.application.ports.in.CompanyUnitSettingsQuery;
import com.parsun.parsun_api.platform.company.units.application.update.request.UpdateCompanyUnitsRequest;
import com.parsun.parsun_api.platform.company.units.application.update.use_case.UpdateCompanyUnitsUseCase;
import jakarta.validation.Valid;
import org.springframework.http.ResponseEntity;
import org.springframework.security.access.prepost.PreAuthorize;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequestMapping("/api/company/units")
public class CompanyUnitSettingsController {

    private final CompanyUnitSettingsQuery query;
    private final UpdateCompanyUnitsUseCase updateUseCase;

    public CompanyUnitSettingsController(CompanyUnitSettingsQuery query,
            UpdateCompanyUnitsUseCase updateUseCase) {
        this.query = query;
        this.updateUseCase = updateUseCase;
    }

    @GetMapping
    @PreAuthorize("hasAuthority('COMPANY_VIEW')")
    public ResponseEntity<CompanyUnitsResponse> get() {
        return ResponseEntity.ok(query.get());
    }

    @GetMapping("/presets")
    @PreAuthorize("hasAuthority('COMPANY_VIEW')")
    public ResponseEntity<List<UnitPresetResponse>> presets() {
        return ResponseEntity.ok(query.presets());
    }

    @PutMapping
    @PreAuthorize("hasAuthority('COMPANY_EDIT')")
    public ResponseEntity<CompanyUnitsResponse> update(
            @Valid @RequestBody UpdateCompanyUnitsRequest request) {
        return ResponseEntity.ok(updateUseCase.execute(request));
    }
}
