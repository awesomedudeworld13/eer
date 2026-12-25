// style: class
import java.util.*;
import java.util.function.Predicate;

public class Inventory {
    interface Item {
        String name();

        int cents();

        default String label() { return name() + " (" + String.format("%.2f", cents() / 100.0) + ")"; }
    }

    interface Perishable extends Item {
        int daysLeft();

        default boolean isExpired() { return daysLeft() <= 0; }

        // The older, the cheaper
        default int reducedCents() { return isExpired() ? 0 : daysLeft() <= 2 ? cents() / 2 : cents(); }
    }

    record Tool(String name, int cents, double kilograms) implements Item { }

    record Food(String name, int cents, int daysLeft) implements Perishable {
        Food aged(int days) { return new Food(name, cents, daysLeft - days); }
    }

    static final class Bundle implements Item {
        private final String name;
        private final List<Item> parts;

        Bundle(String name, Item... parts) {
            this.name = name;
            this.parts = List.of(parts);
        }

        @Override
        public String name() { return name; }

        // A tenth cheaper than its parts
        @Override
        public int cents() {
            int sum = 0;
            for (Item i : parts) sum += i.cents();
            return sum * 9 / 10;
        }

        @Override
        public String label() { return Item.super.label() + " of " + parts.size(); }
    }

    static class OutOfStock extends RuntimeException {
        OutOfStock(String name, int wanted, int left) { super("only " + left + " of " + wanted + " " + name + " left"); }
    }

    static class Store {
        private final Map<String, Item> items = new TreeMap<>();
        private final Map<String, Integer> stock = new HashMap<>();
        private final List<String> reorders = new ArrayList<>();

        void put(Item item, int count) {
            items.put(item.name(), item);
            stock.merge(item.name(), count, Integer::sum);
        }

        int left(String name) { return stock.getOrDefault(name, 0); }

        int take(String name, int count) {
            int left = left(name);
            if (left < count) throw new OutOfStock(name, count, left);
            stock.put(name, left - count);
            if (left - count < 3) reorders.add(name + "*" + (10 - left + count));
            return items.get(name).cents() * count;
        }

        long value() {
            long value = 0;
            for (Map.Entry<String, Integer> e : stock.entrySet()) {
                Item item = items.get(e.getKey());
                int cents = item instanceof Perishable p ? p.reducedCents() : item.cents();
                value += (long) cents * e.getValue();
            }
            return value;
        }

        List<Item> find(Predicate<Item> test, Comparator<Item> order) {
            List<Item> found = new ArrayList<>();
            for (Item i : items.values()) if (test.test(i)) found.add(i);
            found.sort(order);
            return found;
        }

        void sleep(int days) {
            items.replaceAll((name, item) -> item instanceof Food f ? f.aged(days) : item);
            Iterator<Map.Entry<String, Item>> it = items.entrySet().iterator();
            while (it.hasNext()) {
                Item item = it.next().getValue();
                if (item instanceof Perishable p && p.isExpired()) {
                    System.out.println("throwing away " + stock.remove(item.name()) + " " + item.name());
                    it.remove();
                }
            }
        }

        void print() {
            System.out.println("+" + "-".repeat(12) + "+" + "-".repeat(6) + "+" + "-".repeat(10) + "+");
            for (Item i : items.values()) System.out.printf("|%-12s|%6d|%,10d|%n", i.name(), left(i.name()), i.cents());
            System.out.println("+" + "-".repeat(12) + "+" + "-".repeat(6) + "+" + "-".repeat(10) + "+");
        }
    }

    public static void main(String[] args) {
        Store store = new Store();
        Tool hammer = new Tool("hammer", 1599, 0.8);
        Tool saw = new Tool("saw", 123456, 12.5);
        Food milk = new Food("milk", 129, 4);
        Food cheese = new Food("cheese", 450, 9);
        store.put(hammer, 10);
        store.put(saw, 2);
        store.put(milk, 20);
        store.put(cheese, 6);
        store.put(new Bundle("picnic", milk, cheese, new Food("bread", 200, 1)), 3);
        store.put(milk, 5);
        store.print();
        System.out.println("value " + store.value());

        String[] orders = {"hammer 8", "saw 3", "milk 10", "picnic 1", "nail 1", "cheese 4"};
        int income = 0;
        for (String order : orders) {
            String[] parts = order.split(" ");
            try {
                int paid = store.take(parts[0], Integer.parseInt(parts[1]));
                income += paid;
                System.out.println(order + ": " + paid);
            } catch (OutOfStock e) {
                System.out.println(order + ": " + e.getMessage());
            }
        }
        System.out.println("income " + income + ", reorders " + store.reorders);

        for (Item i : store.find(i -> i.cents() < 2000, Comparator.comparing(Item::cents))) System.out.print(i.label() + "; ");
        System.out.println();
        for (Item i : store.find(i -> i instanceof Tool, Comparator.comparing(Item::name).reversed())) System.out.print(i + "; ");
        System.out.println();
        store.sleep(2);
        System.out.println("value " + store.value() + " " + store.items.get("milk"));
        store.sleep(3);
        System.out.println("value " + store.value() + " " + store.items.keySet());
        store.print();
    }
}
