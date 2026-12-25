// style: class
import java.util.*;
import java.util.function.*;

public class Comparators {
    record Person(String name, int age, double height, String city) {
        @Override
        public String toString() { return name; }
    }

    static final List<Person> PEOPLE = List.of(
        new Person("Dora", 31, 1.70, "Rome"), new Person("Abe", 25, 1.82, "Oslo"), new Person("Cleo", 31, 1.65, "Oslo"),
        new Person("Ben", 25, 1.75, null), new Person("Eve", 40, 1.70, "Rome"));

    static void show(String label, Comparator<Person> order) {
        List<Person> sorted = new ArrayList<>(PEOPLE);
        sorted.sort(order);
        System.out.println(label + " " + sorted);
    }

    static <T, K extends Comparable<K>> Comparator<T> by(Function<T, K> key) {
        return (a, b) -> key.apply(a).compareTo(key.apply(b));
    }

    static <T> Comparator<T> first(List<Comparator<T>> orders) {
        return (a, b) -> {
            for (Comparator<T> c : orders) {
                int result = c.compare(a, b);
                if (result != 0) return result;
            }
            return 0;
        };
    }

    public static void main(String[] args) {
        show("name", Comparator.comparing(Person::name));
        show("name length", Comparator.comparing(p -> p.name().length()));
        // Equal elements keep their order.
        show("age", Comparator.comparingInt(Person::age));
        show("age down", Comparator.comparingInt(Person::age).reversed());
        show("height", Comparator.comparingDouble(Person::height));
        show("age, name", Comparator.comparing(Person::age).thenComparing(Person::name));
        show("age, name down", Comparator.comparing(Person::age).thenComparing(Person::name, Comparator.reverseOrder()));
        show("(age, name) down", Comparator.comparing(Person::age).thenComparing(Person::name).reversed());
        show("age down, height",
            Comparator.comparing(Person::age, Comparator.reverseOrder()).thenComparingDouble(Person::height));
        show("height, age down", Comparator.comparingDouble(Person::height).thenComparing((a, b) -> b.age() - a.age()));
        show("height, age", Comparator.comparingDouble(Person::height).thenComparingInt(Person::age));
        show("city, nulls first", Comparator.comparing(Person::city, Comparator.nullsFirst(Comparator.naturalOrder())));
        show("city down, nulls last", Comparator.comparing(Person::city, Comparator.nullsLast(Comparator.reverseOrder())));
        show("last letter", Comparator.comparing((Person p) -> p.name().charAt(p.name().length() - 1)).reversed());
        show("lambda", (a, b) -> a.name().charAt(1) - b.name().charAt(1));
        show("own by", by(Person::name));
        show("own list", first(List.of(by(p -> p.age() / 10), by(p -> -p.height()), by(Person::name))));
        show("all equal", (a, b) -> 0);

        System.out.println(Collections.min(PEOPLE, Comparator.comparing(Person::height)) + " "
            + Collections.max(PEOPLE, Comparator.comparingInt(Person::age)) + " "
            + Collections.max(PEOPLE, Comparator.comparing(p -> p.name().length())));

        Comparator<Integer> natural = Comparator.naturalOrder();
        Comparator<Integer> reverse = Collections.reverseOrder();
        System.out.println(natural.compare(1, 2) + " " + reverse.compare(1, 2) + " " + natural.reversed().compare(2, 2) + " "
            + Collections.reverseOrder(reverse).compare(1, 2));

        List<String> words = new ArrayList<>(List.of("pear", "Fig", "apple", "fig", "Banana", "kiwi"));
        words.sort(null);
        System.out.println(words);
        words.sort(String::compareToIgnoreCase);
        System.out.println(words);
        words.sort(String.CASE_INSENSITIVE_ORDER.reversed());
        System.out.println(words);
        words.sort(Comparator.comparing(String::length).thenComparing(Comparator.naturalOrder()));
        System.out.println(words);
        words.sort(Comparator.comparing(s -> s.charAt(s.length() - 1)));
        System.out.println(words);
        words.sort(Comparator.comparing(String::toLowerCase, (a, b) -> b.compareTo(a)));
        System.out.println(words);
        words.add(null);
        words.add(0, null);
        words.sort(Comparator.nullsLast(Comparator.comparing(String::length)));
        System.out.println(words);

        Integer[] numbers = {5, -3, 8, 0, -9, 7};
        Arrays.sort(numbers, Comparator.comparing(Math::abs));
        System.out.println(Arrays.toString(numbers));
        Arrays.sort(numbers, Collections.reverseOrder());
        System.out.println(Arrays.toString(numbers));
        Arrays.sort(numbers, Comparator.comparing((Integer x) -> x % 2 != 0).thenComparing(x -> x));
        System.out.println(Arrays.toString(numbers));
        int[][] points = {{3, 1}, {1, 2}, {3, 0}, {1, 1}};
        Arrays.sort(points, (p, q) -> p[0] != q[0] ? Integer.compare(p[0], q[0]) : Integer.compare(p[1], q[1]));
        System.out.println(Arrays.deepToString(points));
        Arrays.sort(points, Comparator.comparingInt(p -> p[0] - p[1]));
        System.out.println(Arrays.deepToString(points));

        TreeMap<String, Integer> byLength
            = new TreeMap<>(Comparator.comparing(String::length).thenComparing(Comparator.reverseOrder()));
        for (String s : List.of("bb", "a", "ccc", "c", "aa")) byLength.put(s, byLength.size());
        System.out.println(byLength);
        PriorityQueue<Person> queue = new PriorityQueue<>(Comparator.comparing(Person::age).thenComparing(Person::height));
        queue.addAll(PEOPLE);
        while (!queue.isEmpty()) System.out.print(queue.poll() + " ");
        System.out.println();
        Map<String, Integer> scores = new HashMap<>(Map.of("x", 3, "y", 9, "z", 3));
        List<Map.Entry<String, Integer>> entries = new ArrayList<>(scores.entrySet());
        entries.sort(Map.Entry.<String, Integer>comparingByValue().reversed().thenComparing(Map.Entry.comparingByKey()));
        System.out.println(entries);
    }
}
