package com.example.ledger;

/** Dependency-free checks (run: java -ea -cp build com.example.ledger.LedgerTest). */
public final class LedgerTest {
    private LedgerTest() {}

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    public static void main(String[] args) {
        check(Money.format(1.005).equals("1.01"), "format HALF_UP on decimal digits");
        check(Money.format(0.125).equals("0.13"), "format 0.125");
        check(Money.whole(-2.5) == -2, "Math.round(-2.5)");
        check(Money.whole(2.5) == 3, "Math.round(2.5)");
        Ledger l = new Ledger();
        l.add("a,1,,");
        l.add("a,2");
        check(l.totals().get("a") == 3.0, "merge");
        boolean threw = false;
        try {
            l.add("onlyname,,");
        } catch (IllegalArgumentException e) {
            threw = e.getMessage().equals("bad line: onlyname,,");
        }
        check(threw, "trailing empty fields are dropped");
        System.out.println("LedgerTest: all checks passed");
    }
}
