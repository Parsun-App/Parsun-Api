package com.parsun.parsun_api.catalog.products.domain.valueobjects;

import java.util.Locale;

public enum LotType {
    BOX("Caja"),
    BAG("Bolsa"),
    PACK("Bulto"),
    SACK("Saco"),
    CASE("Caja máster"),
    ROLL("Rollo"),
    PALLET("Pallet"),
    CONTAINER("Contenedor"),
    DOZEN("Docena"),
    PAIR("Par"),
    OTHER("Otro");

    private final String label;

    LotType(String label) {
        this.label = label;
    }

    public String label() {
        return label;
    }

    public static LotType from(String code) {
        if (code == null || code.isBlank()) {
            throw new IllegalArgumentException("Lot type is required");
        }
        try {
            return valueOf(code.trim().toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException unknown) {
            throw new IllegalArgumentException("Unknown lot type: " + code);
        }
    }

    public static LotType fromOrNull(String code) {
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
