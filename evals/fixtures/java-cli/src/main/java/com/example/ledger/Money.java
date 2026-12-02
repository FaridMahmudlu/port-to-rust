package com.example.ledger;

/** Formatting and rounding helpers. They reproduce java.lang semantics on purpose. */
final class Money {
    private Money() {}

    /** HALF_UP on the decimal string of the double: format(1.005) is "1.01". */
    static String format(double amount) {
        return String.format(java.util.Locale.ROOT, "%.2f", amount);
    }

    /** Math.round: half toward positive infinity, so round(-2.5) is -2. */
    static long whole(double amount) {
        return Math.round(amount);
    }
}
