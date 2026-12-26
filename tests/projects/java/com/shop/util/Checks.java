package com.shop.util;

public final class Checks {
    private Checks() { }
    static int calls = 0;
    public static final String CURRENCY = "$";

    public static int range(int x, int low, int high) {
        calls++;
        if (x < low || x > high) throw new IllegalArgumentException(x + " is not in " + low + ".." + high);
        return x;
    }
    public static String money(int cents) { return String.format("%s%d.%02d", CURRENCY, cents / 100, cents % 100); }
    public static int calls() { return calls; }
}
