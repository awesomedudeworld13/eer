// style: class
// uses: anonymous class, local class, local record, local enum, local interface, instance initialiser block
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.function.Supplier;

public class AnonymousAndLocalClasses {
    interface Greeter {
        String greet(String name);

        default String twice(String name) { return greet(name) + greet(name); }
    }

    static abstract class Machine {
        private final int power;

        Machine(int power) { this.power = power; }

        abstract int work(int hours);

        int day() { return work(power); }
    }

    private int field = 1;

    Runnable changer(int by) {
        return new Runnable() {
            int runs = 0;

            @Override
            public void run() {
                runs++;
                field += by * runs;
            }
        };
    }

    static Greeter polite(String title) {
        String prefix = "Dear " + title;
        return new Greeter() {
            private int count = 0;

            @Override
            public String greet(String name) {
                count++;
                return prefix + " " + name + " #" + count + ". ";
            }
        };
    }

    static List<Supplier<Integer>> suppliers() {
        List<Supplier<Integer>> result = new ArrayList<>();
        for (int i = 0; i < 3; i++) {
            final int base = i * 10;
            result.add(new Supplier<Integer>() {
                private int next = base;

                public Integer get() { return next++; }
            });
        }
        return result;
    }

    static int countDown(int from) {
        class Step {
            final int n;

            Step(int n) { this.n = n; }

            int follow() { return n == 0 ? from : new Step(n - 1).follow() + 1; }
        }
        return new Step(from).follow();
    }

    public static void main(String[] args) {
        Greeter simple = new Greeter() {
            public String greet(String name) { return "Hi " + name + "! "; }
        };
        System.out.println(simple.greet("Ann") + simple.twice("Bob"));
        Greeter polite = polite("Dr.");
        System.out.println(polite.twice("Who") + polite("Ms.").greet("Marple"));

        Machine doubler = new Machine(8) {
            @Override
            int work(int hours) { return hours * 2; }
        };
        int bonus = 5;
        Machine tricky = new Machine(8) {
            private int called = 0;

            {
                called = 100;
            }

            @Override
            int work(int hours) { return hours + bonus + ++called; }
        };
        System.out.println(doubler.day() + " " + tricky.day() + " " + tricky.day());

        AnonymousAndLocalClasses object = new AnonymousAndLocalClasses();
        Runnable r = object.changer(10);
        r.run();
        r.run();
        object.changer(1).run();
        System.out.println("field " + object.field);

        List<Supplier<Integer>> suppliers = suppliers();
        for (Supplier<Integer> s : suppliers) s.get();
        System.out.println(suppliers.get(0).get() + " " + suppliers.get(1).get() + " " + suppliers.get(2).get() + " "
            + suppliers.get(2).get());

        List<String> words = new ArrayList<>(List.of("pear", "fig", "banana", "kiwi"));
        words.sort(new Comparator<String>() {
            @Override
            public int compare(String a, String b) {
                int order = a.length() - b.length();
                return order != 0 ? order : a.compareTo(b);
            }
        });
        System.out.println(words);
        Object named = new Object() {
            @Override
            public String toString() { return "an object with a name"; }
        };
        System.out.println(named);

        // Classes, records, enums and interfaces may be declared inside a method.
        int factor = 3;
        class Scaler {
            private int uses = 0;

            int scale(int x) {
                uses++;
                return x * factor;
            }
        }
        Scaler scaler = new Scaler();
        System.out.println(scaler.scale(5) + scaler.scale(6) + " uses " + scaler.uses);
        record Pair(String key, int value) {
            Pair doubled() { return new Pair(key, value * 2); }
        }
        enum Color { RED, GREEN }
        interface Shape { int corners(); }
        class Triangle implements Shape {
            public int corners() { return 3; }
        }
        List<Pair> pairs = new ArrayList<>();
        for (Color c : Color.values()) pairs.add(new Pair(c.name(), c.ordinal() + 1).doubled());
        System.out.println(pairs + " " + new Triangle().corners());
        System.out.println(countDown(4));

        String result = new Greeter() {
            public String greet(String name) { return name.isEmpty() ? "" : greet(name.substring(1)) + name.charAt(0); }
        }.greet("backwards");
        System.out.println(result);
    }
}
