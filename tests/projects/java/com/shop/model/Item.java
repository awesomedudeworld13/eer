package com.shop.model;

import com.shop.util.*;

public class Item implements Comparable<Item> {
    public enum Kind { FOOD, TOOL }
    public static final int MOST = 100;
    private final String name;
    private final int cents;
    private final Kind kind;

    public Item(String name, int cents, Kind kind) {
        this.name = name;
        this.cents = Checks.range(cents, 0, MOST * 100);
        this.kind = kind;
    }
    public String getName() { return name; }
    public int getCents() { return cents; }
    public Kind getKind() { return kind; }
    public Basket alone() { return new Basket().add(this); }        // Basket is in this package
    @Override public int compareTo(Item other) { return Integer.compare(cents, other.cents); }
    @Override public String toString() { return name + " " + Checks.money(cents); }
}
