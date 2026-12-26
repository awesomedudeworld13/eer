package com.shop.app;

import com.shop.model.Basket;
import com.shop.model.Item;
import com.shop.model.Item.Kind;
import java.util.Map;
import java.util.Map.Entry;
import java.util.TreeMap;
import static com.shop.model.Item.Kind.*;
import static com.shop.model.Item.MOST;
import static com.shop.util.Checks.*;
import static java.lang.Math.PI;
import static java.lang.Math.floor;
import static java.lang.Integer.MAX_VALUE;
import static java.util.Map.entry;

public class Main {
    static String title(Object o) { return "<" + o + ">"; }

    public static void main(String[] args) {
        Item apple = new Item("apple", 50, FOOD), saw = new Item("saw", 1999, TOOL);
        Basket basket = new Basket().add(saw).add(apple);
        System.out.println(basket.text() + " = " + money(basket.total()));
        System.out.println(apple.alone().total() + " " + CURRENCY + " " + MOST + " " + calls());
        Kind kind = saw.getKind();
        switch (kind) {
            case TOOL: System.out.println("a tool"); break;
            default: System.out.println("something else");
        }
        System.out.println(floor(PI) + " " + MAX_VALUE);
        Map<String, Integer> counts = new TreeMap<>(Map.ofEntries(entry("b", 2), entry("a", 1)));
        for (Entry<String, Integer> e : counts.entrySet()) System.out.println(title(e.getKey() + e.getValue()));
        try {
            new Item("gold", 1000000, FOOD);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
