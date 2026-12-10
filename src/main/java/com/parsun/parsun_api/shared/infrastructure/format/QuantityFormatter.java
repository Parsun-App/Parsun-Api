package com.parsun.parsun_api.shared.infrastructure.format;

import com.parsun.parsun_api.shared.domain.valueobjects.UnitOfMeasure;
import com.parsun.parsun_api.shared.infrastructure.i18n.ReportMessages;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.text.DecimalFormat;
import java.text.NumberFormat;

public final class QuantityFormatter {

    private static final int MAX_FRACTION_DIGITS = 3;

    private QuantityFormatter() {
    }

    public static String format(BigDecimal quantity, String unitCode) {
        return format(quantity, unitCode, true);
    }

    public static String format(BigDecimal quantity, String unitCode,
            boolean showUnit) {
        if (quantity == null) {
            return "";
        }
        if (!showUnit) {
            return number(quantity, true);
        }
        UnitOfMeasure unit = UnitOfMeasure.fromOrNull(unitCode);
        if (unit == null) {
            return number(quantity, true);
        }
        if (unit == UnitOfMeasure.UNIT) {
            BigDecimal whole = quantity.setScale(0, RoundingMode.HALF_UP);
            return number(whole, false) + " (" + unit.symbol() + ")";
        }
        return number(quantity, true) + " (" + unit.symbol() + ")";
    }

    private static String number(BigDecimal value, boolean allowDecimals) {
        DecimalFormat format = (DecimalFormat) NumberFormat
                .getNumberInstance(ReportMessages.locale());
        format.setGroupingUsed(false);
        format.setMinimumFractionDigits(0);
        format.setMaximumFractionDigits(allowDecimals ? MAX_FRACTION_DIGITS : 0);
        format.setRoundingMode(RoundingMode.HALF_UP);
        return format.format(value);
    }
}
