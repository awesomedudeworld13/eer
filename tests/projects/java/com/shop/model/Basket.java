package com.shop.model;

import java.util.ArrayList;
import java.util.List;
import static java.util.stream.Collectors.joining;

public class Basket {
    private final List<Item> items = new ArrayList<>();

    public Basket add(Item item) {
        items.add(item);
        return this;
    }
    public int total() { return items.stream().mapToInt(Item::getCents).sum(); }
    public String text() { return items.stream().sorted().map(Item::toString).collect(joining(", ")); }
}
