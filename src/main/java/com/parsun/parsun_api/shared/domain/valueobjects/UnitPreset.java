package com.parsun.parsun_api.shared.domain.valueobjects;

import java.util.List;
import java.util.Locale;

public enum UnitPreset {
    RETAIL("Comercio / Retail", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.KG, UnitOfMeasure.G, UnitOfMeasure.L,
            UnitOfMeasure.ML, UnitOfMeasure.M, UnitOfMeasure.CM,
            UnitOfMeasure.M2)),

    CONSTRUCTION("Construcción / Ferretería", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.KG, UnitOfMeasure.G, UnitOfMeasure.L,
            UnitOfMeasure.ML, UnitOfMeasure.M, UnitOfMeasure.CM,
            UnitOfMeasure.MM, UnitOfMeasure.M2, UnitOfMeasure.M3,
            UnitOfMeasure.T, UnitOfMeasure.IN, UnitOfMeasure.FT,
            UnitOfMeasure.YD)),

    FOOD("Alimentos / Abarrotes", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.KG, UnitOfMeasure.G, UnitOfMeasure.L,
            UnitOfMeasure.ML, UnitOfMeasure.LB, UnitOfMeasure.OZ,
            UnitOfMeasure.GAL)),

    TEXTILE("Textil / Confección", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.M, UnitOfMeasure.CM, UnitOfMeasure.MM,
            UnitOfMeasure.M2, UnitOfMeasure.KG, UnitOfMeasure.G,
            UnitOfMeasure.YD, UnitOfMeasure.IN, UnitOfMeasure.FT)),

    PHARMA("Farmacia / Química", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.MG, UnitOfMeasure.G, UnitOfMeasure.KG,
            UnitOfMeasure.ML, UnitOfMeasure.L, UnitOfMeasure.OZ)),

    INDUSTRIAL("Metalmecánica / Industrial", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.KG, UnitOfMeasure.G, UnitOfMeasure.T,
            UnitOfMeasure.M, UnitOfMeasure.CM, UnitOfMeasure.MM,
            UnitOfMeasure.M2, UnitOfMeasure.M3, UnitOfMeasure.L,
            UnitOfMeasure.ML)),

    AGRO("Agro / Granos", List.of(UnitOfMeasure.KG, UnitOfMeasure.G,
            UnitOfMeasure.T, UnitOfMeasure.LB, UnitOfMeasure.OZ,
            UnitOfMeasure.L, UnitOfMeasure.ML)),

    FUEL("Lubricantes / Combustibles", List.of(UnitOfMeasure.L,
            UnitOfMeasure.ML, UnitOfMeasure.GAL, UnitOfMeasure.QT,
            UnitOfMeasure.PT, UnitOfMeasure.FLOZ)),

    OFFICE("Papelería / Oficina", List.of(UnitOfMeasure.UNIT,
            UnitOfMeasure.KG, UnitOfMeasure.G, UnitOfMeasure.M,
            UnitOfMeasure.CM)),

    CUSTOM("Personalizado", List.of(UnitOfMeasure.UNIT));

    private final String label;
    private final List<UnitOfMeasure> recommendedUnits;

    UnitPreset(String label, List<UnitOfMeasure> recommendedUnits) {
        this.label = label;
        this.recommendedUnits = List.copyOf(recommendedUnits);
    }

    public String label() {
        return label;
    }

    public List<UnitOfMeasure> recommendedUnits() {
        return recommendedUnits;
    }

    public static UnitPreset from(String code) {
        if (code == null || code.isBlank()) {
            throw new IllegalArgumentException("Unit preset is required");
        }
        try {
            return valueOf(code.trim().toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException unknown) {
            throw new IllegalArgumentException(
                    "Unknown unit preset: " + code);
        }
    }

    public static UnitPreset fromOrNull(String code) {
        if (code == null || code.isBlank()) {
            return null;
        }
        try {
            return valueOf(code.trim().toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException unknown) {
            return null;
        }
    }
}
