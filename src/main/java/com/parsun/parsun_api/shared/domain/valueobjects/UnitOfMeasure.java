package com.parsun.parsun_api.shared.domain.valueobjects;

import java.util.Arrays;
import java.util.Locale;

public enum UnitOfMeasure {
    UNIT("Unidad", "u", Kind.COUNT, 0),

    MM("Milímetro", "mm", Kind.LENGTH, 3),
    CM("Centímetro", "cm", Kind.LENGTH, 3),
    M("Metro", "m", Kind.LENGTH, 3),
    KM("Kilómetro", "km", Kind.LENGTH, 3),
    IN("Pulgada", "in", Kind.LENGTH, 3),
    FT("Pie", "ft", Kind.LENGTH, 3),
    YD("Yarda", "yd", Kind.LENGTH, 3),

    MM2("Milímetro cuadrado", "mm²", Kind.AREA, 3),
    CM2("Centímetro cuadrado", "cm²", Kind.AREA, 3),
    M2("Metro cuadrado", "m²", Kind.AREA, 3),
    KM2("Kilómetro cuadrado", "km²", Kind.AREA, 3),
    IN2("Pulgada cuadrada", "in²", Kind.AREA, 3),
    FT2("Pie cuadrado", "ft²", Kind.AREA, 3),
    YD2("Yarda cuadrada", "yd²", Kind.AREA, 3),

    ML("Mililitro", "ml", Kind.VOLUME, 3),
    CL("Centilitro", "cl", Kind.VOLUME, 3),
    DL("Decilitro", "dl", Kind.VOLUME, 3),
    L("Litro", "L", Kind.VOLUME, 3),
    HL("Hectolitro", "hl", Kind.VOLUME, 3),
    M3("Metro cúbico", "m³", Kind.VOLUME, 3),
    CM3("Centímetro cúbico", "cm³", Kind.VOLUME, 3),
    GAL("Galón", "gal", Kind.VOLUME, 3),
    QT("Cuarto", "qt", Kind.VOLUME, 3),
    PT("Pinta", "pt", Kind.VOLUME, 3),
    FLOZ("Onza líquida", "fl oz", Kind.VOLUME, 3),

    MG("Miligramo", "mg", Kind.WEIGHT, 3),
    G("Gramo", "g", Kind.WEIGHT, 3),
    KG("Kilogramo", "kg", Kind.WEIGHT, 3),
    T("Tonelada", "t", Kind.WEIGHT, 3),
    OZ("Onza", "oz", Kind.WEIGHT, 3),
    LB("Libra", "lb", Kind.WEIGHT, 3);

    public enum Kind {
        COUNT, LENGTH, AREA, VOLUME, WEIGHT
    }

    private final String label;
    private final String symbol;
    private final Kind kind;
    private final int quantityScale;

    UnitOfMeasure(String label, String symbol, Kind kind,
            int quantityScale) {
        this.label = label;
        this.symbol = symbol;
        this.kind = kind;
        this.quantityScale = quantityScale;
    }

    public String label() {
        return label;
    }

    public String symbol() {
        return symbol;
    }

    public Kind kind() {
        return kind;
    }

    public int quantityScale() {
        return quantityScale;
    }

    public boolean allowsDecimals() {
        return kind != Kind.COUNT;
    }

    public static UnitOfMeasure from(String code) {
        if (code == null || code.isBlank()) {
            throw new IllegalArgumentException("Unit of measure is required");
        }
        try {
            return valueOf(code.trim().toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException unknown) {
            throw new IllegalArgumentException(
                    "Unknown unit of measure: " + code);
        }
    }

    public static UnitOfMeasure fromOrNull(String code) {
        if (code == null || code.isBlank()) {
            return null;
        }
        return Arrays.stream(values())
                .filter(unit -> unit.name().equalsIgnoreCase(code.trim()))
                .findFirst().orElse(null);
    }
}
