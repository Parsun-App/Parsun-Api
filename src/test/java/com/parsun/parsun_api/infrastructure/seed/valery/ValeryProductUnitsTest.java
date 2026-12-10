package com.parsun.parsun_api.infrastructure.seed.valery;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import org.junit.jupiter.api.Test;

import static org.assertj.core.api.Assertions.assertThat;

class ValeryProductUnitsTest {

    @Test
    void should_resolve_nylon_codes_to_meters() {
        assertThat(ValeryProductUnits.resolve("NYLON 070"))
                .isEqualTo(UnitOfMeasure.M);
        assertThat(ValeryProductUnits.resolve("NYLON 040-S"))
                .isEqualTo(UnitOfMeasure.M);
    }

    @Test
    void should_resolve_monet_codes_to_kilograms() {
        assertThat(ValeryProductUnits.resolve("MONET-0,8"))
                .isEqualTo(UnitOfMeasure.KG);
        assertThat(ValeryProductUnits.resolve("MONET-1"))
                .isEqualTo(UnitOfMeasure.KG);
    }

    @Test
    void should_resolve_weight_products_to_kilograms() {
        assertThat(ValeryProductUnits.resolve("ANCLA01"))
                .isEqualTo(UnitOfMeasure.KG);
        assertThat(ValeryProductUnits.resolve("EST-001"))
                .isEqualTo(UnitOfMeasure.KG);
        assertThat(ValeryProductUnits.resolve("CLAVO008"))
                .isEqualTo(UnitOfMeasure.KG);
    }

    @Test
    void should_keep_count_products_as_units() {
        assertThat(ValeryProductUnits.resolve("ANZUELO N 12"))
                .isEqualTo(UnitOfMeasure.UNIT);
        assertThat(ValeryProductUnits.resolve("ANZUELO N 8-M"))
                .isEqualTo(UnitOfMeasure.UNIT);
        assertThat(ValeryProductUnits.resolve("GIRADORES 5/0"))
                .isEqualTo(UnitOfMeasure.UNIT);
        assertThat(ValeryProductUnits.resolve("0.40 X 4\""))
                .isEqualTo(UnitOfMeasure.UNIT);
    }

    @Test
    void should_default_to_unit_for_unknown_or_blank_codes() {
        assertThat(ValeryProductUnits.resolve("T85-05020002"))
                .isEqualTo(UnitOfMeasure.UNIT);
        assertThat(ValeryProductUnits.resolve(null))
                .isEqualTo(UnitOfMeasure.UNIT);
        assertThat(ValeryProductUnits.resolve("   "))
                .isEqualTo(UnitOfMeasure.UNIT);
    }
}
