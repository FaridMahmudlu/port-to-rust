package com.example.ledger;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import java.util.Map;

/** Usage: ledger <scale>; reads "account,amount" lines from stdin. */
public final class Main {
    private Main() {}

    public static void main(String[] args) throws IOException {
        if (args.length != 1) {
            System.err.println("usage: ledger <scale>");
            System.exit(2);
        }
        int scale = Integer.parseInt(args[0]);  // NumberFormatException -> JVM exit 1
        Ledger ledger = new Ledger();
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        String line;
        int n = 0;
        while ((line = in.readLine()) != null) {
            n++;
            if (line.isBlank()) {
                continue;
            }
            try {
                ledger.add(line);
            } catch (IllegalArgumentException e) {  // includes NumberFormatException
                System.err.println("line " + n + ": " + e.getMessage());
            }
        }
        System.out.println("totals: " + ledger.totals());  // HashMap iteration order
        for (Map.Entry<String, Double> e : ledger.totals().entrySet()) {
            double scaled = e.getValue() * scale;
            System.out.println(e.getKey() + " " + scaled + " " + Money.format(e.getValue()) + " " + Money.whole(e.getValue()));
        }
        System.out.println("sum: " + ledger.sum());
        System.out.println("checksum: " + ledger.checksum());
        System.out.println("overflow: " + (scale * 1_000_000_000));
    }
}
