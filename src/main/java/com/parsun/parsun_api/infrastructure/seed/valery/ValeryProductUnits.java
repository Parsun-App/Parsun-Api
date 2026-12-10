package com.parsun.parsun_api.infrastructure.seed.valery;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;

import java.util.Locale;

public final class ValeryProductUnits {

    private ValeryProductUnits() {
    }

    public static UnitOfMeasure resolve(String code) {
        String value = code == null ? "" : code.trim().toUpperCase(Locale.ROOT);
        if (value.startsWith("NYLON")) {
            return UnitOfMeasure.M;
        }
        if (value.startsWith("MONET")) {
            return UnitOfMeasure.KG;
        }
        if (value.startsWith("ANCLA") || value.startsWith("ESTOPA")
                || value.equals("EST-001") || value.equals("CLAVO008")) {
            return UnitOfMeasure.KG;
        }
        return UnitOfMeasure.UNIT;
    }
}
