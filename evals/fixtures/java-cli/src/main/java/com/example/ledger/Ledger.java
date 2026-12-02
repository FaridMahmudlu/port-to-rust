package com.example.ledger;

import java.util.HashMap;
import java.util.Map;

/** Totals per account. */
final class Ledger {
    private final Map<String, Double> totals = new HashMap<>();
    private int checksum;

    /**
     * Parses "account,amount[,memo...]". Trailing empty fields are dropped by
     * String.split, so "a,1,," has two fields.
     */
    void add(String line) {
        String[] f = line.trim().split(",");
        if (f.length < 2) {
            throw new IllegalArgumentException("bad line: " + line.trim());
        }
        double amount = Double.parseDouble(f[1]);
        totals.merge(f[0], amount, Double::sum);
        checksum = checksum * 31 + f[0].hashCode();  // int arithmetic wraps
    }

    Map<String, Double> totals() {
        return totals;
    }

    int checksum() {
        return checksum;
    }

    double sum() {
        double s = 0;
        for (double v : totals.values()) {  // HashMap order affects float summation
            s += v;
        }
        return s;
    }
}
