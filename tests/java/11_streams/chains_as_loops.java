// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

// Chains that the compiler can turn into one loop have to act like the ones it cannot.
public class chains_as_loops {
    record Item(String name, int size) {}
    static StringBuilder log = new StringBuilder();
    static int noted(String what, int x) { log.append(what).append(x).append(' '); return x; }
    static void show(Object result) { System.out.println(result + " | " + log); log.setLength(0); }
    static int[] numbers(int n) { log.append("made "); int[] a = new int[n]; for (int i = 0; i < n; i++) a[i] = i; return a; }
    static int calls = 0;
    static Predicate<Integer> odd() { log.append("odd "); return x -> x % 2 != 0; }

    static void attempt(String name, Supplier<Object> work) {
        try { show(name + " " + work.get()); }
        catch (RuntimeException e) { show(name + " " + e.getClass().getSimpleName()); }
    }

    public static void main(String[] args) {
        // One value after the other, and only as many as it takes.
        show(Arrays.stream(numbers(6)).filter(x -> noted("f", x) % 2 == 0).map(x -> noted("m", x) * 2).peek(x -> noted("p", x)).sum());
        show(Arrays.stream(numbers(6)).peek(x -> noted("p", x)).anyMatch(x -> x == 3));
        show(Arrays.stream(numbers(6)).peek(x -> noted("p", x)).allMatch(x -> x < 2));
        show(Arrays.stream(numbers(4)).peek(x -> noted("p", x)).noneMatch(x -> x > 9));
        show(Arrays.stream(numbers(6)).peek(x -> noted("p", x)).filter(x -> x > 2).findFirst());
        show(Arrays.stream(numbers(9)).peek(x -> noted("p", x)).takeWhile(x -> x < 3).map(x -> x + 1).boxed().toList());
        show(Arrays.stream(numbers(4)).filter(x -> x > 1).peek(x -> noted("p", x)).count());
        show(Stream.of("b", "a", "c").map(s -> s + s).peek(s -> log.append(s)).sorted().map(s -> s.toUpperCase()).toList());
        show(IntStream.iterate(1, x -> x * 2).peek(x -> noted("i", x)).limit(5).filter(x -> x > 2).map(x -> noted("m", x)).sum());
        show(IntStream.range(0, 4).flatMap(x -> IntStream.range(0, x)).filter(x -> x > 0).mapToObj(x -> "n" + x).toList());

        // Empty, and at the limits.
        int[] none = {};
        System.out.println(Arrays.stream(none).map(x -> x + 1).sum() + " " + Arrays.stream(none).max() + " " + Arrays.stream(none).average()
            + " " + Arrays.stream(none).filter(x -> true).count() + " " + Arrays.stream(none).allMatch(x -> false) + " " + Arrays.stream(none).anyMatch(x -> true)
            + " " + Arrays.stream(none).reduce((a, b) -> a + b) + " " + Arrays.stream(none).findFirst() + " " + Arrays.stream(none).boxed().toList());
        int most = Integer.MAX_VALUE;
        System.out.println(IntStream.rangeClosed(most - 2, most).map(x -> x - most).sum() + " " + IntStream.rangeClosed(most - 1, most).sum()
            + " " + IntStream.rangeClosed(most - 1, most).average() + " " + IntStream.rangeClosed(5, 4).count() + " " + IntStream.range(5, -5).map(x -> x).max()
            + " " + IntStream.rangeClosed(Integer.MIN_VALUE, Integer.MIN_VALUE + 1).min() + " " + LongStream.range(Long.MAX_VALUE - 2, Long.MAX_VALUE).map(x -> x).max());
        System.out.println(IntStream.range(0, 100000).map(x -> x * 50000).sum() + " " + IntStream.range(0, 100000).mapToLong(x -> x * 50000L).sum());

        // Doubles add up in the same way, whatever gets lost.
        double[] d = {1e16, 1, -1e16, 0.1, 0.2, 0.3};
        double[] odd = {1, Double.NaN, 3}, zero = {0.0, -0.0}, big = {Double.MAX_VALUE, Double.MAX_VALUE};
        System.out.println(Arrays.stream(d).sum() + " " + Arrays.stream(d).map(x -> x / 3).sum() + " " + Arrays.stream(d).average() + " " + Arrays.stream(d).min());
        System.out.println(Arrays.stream(odd).max() + " " + Arrays.stream(odd).min() + " " + Arrays.stream(zero).min() + " " + Arrays.stream(zero).max()
            + " " + Arrays.stream(big).sum() + " " + Arrays.stream(odd).sum() + " " + Arrays.stream(d).reduce(0, (a, b) -> a + b));
        System.out.println(IntStream.of(1, 2, 3).asDoubleStream().map(Math::sqrt).sum() + " " + IntStream.of(1, 2).asLongStream().sum()
            + " " + IntStream.of(3, 4).mapToDouble(x -> x / 2.0).max() + " " + Arrays.toString(IntStream.of(3, 1).map(x -> -x).toArray()));

        // Lambdas that use and change what is around them.
        int[] count = {0};
        int limit = args.length + 3;
        List<Integer> list = new ArrayList<>(List.of(4, 1, 5, 2, 3));
        list.stream().filter(x -> x > limit).forEach(x -> count[0] += x);
        list.stream().forEach(x -> { if (x == 5) return; count[0]++; });
        System.out.println(count[0] + " " + list.stream().map(x -> x * limit).filter(x -> x % 2 == 0).toList());
        List<Supplier<Integer>> later = IntStream.range(0, 3).<Supplier<Integer>>mapToObj(i -> () -> i * limit).toList();
        for (var s : later) System.out.print(s.get() + " ");
        System.out.println(list.stream().mapToInt(Integer::intValue).map(x -> list.stream().filter(y -> y < x).mapToInt(y -> y).sum()).sum());
        System.out.println(list.stream().reduce(0, (a, b) -> a * 10 + b) + " " + list.stream().reduce((a, b) -> a - b) + " " + list.stream().reduce(1, Integer::max));

        // Objects, texts, sets and null.
        List<Item> items = List.of(new Item("pen", 3), new Item("cup", 8), new Item("book", 5));
        System.out.println(items.stream().filter(i -> i.size() > 3).map(Item::name).toList() + " " + items.stream().mapToInt(Item::size).average()
            + " " + items.stream().map(i -> i.name()).reduce("", (a, b) -> a + b.charAt(0)) + " " + items.stream().filter(i -> i.size() > 9).findAny());
        System.out.println(new TreeSet<>(Set.of(3, 1, 2)).stream().map(x -> "s" + x).toList() + " " + Stream.of("x", null, "z").map(s -> s == null ? "-" : s).toList()
            + " " + Stream.of("x", null).filter(s -> s == null).toList() + " " + Stream.of("a", "bb").mapToInt(String::length).sum());
        Function<Object, String> any = o -> "<" + o + ">";
        Predicate<Object> some = o -> o != null;
        System.out.println(list.stream().map(any).filter(some).toList() + " " + list.stream().filter(odd()).toList());

        // Mistakes come at the same moment.
        attempt("division", () -> Arrays.stream(numbers(4)).peek(x -> noted("p", x)).map(x -> 6 / (2 - x)).sum());
        attempt("null item", () -> Stream.of("a", null, "c").peek(s -> log.append(s)).mapToInt(s -> s.length()).sum());
        attempt("null found", () -> Stream.of((String) null, "a").findFirst());
        attempt("null array", () -> { int[] a = null; return Arrays.stream(a).map(x -> noted("m", x)).sum(); });
        attempt("null list", () -> { List<Integer> a = null; return a.stream().map(x -> noted("m", x)).toList(); });
        attempt("fixed", () -> { list.stream().map(x -> x).toList().add(1); return 0; });
        attempt("changed", () -> { List<Integer> a = new ArrayList<>(list); a.stream().forEach(x -> { if (x == 4) a.add(1); }); return a; });
        attempt("negative", () -> IntStream.range(0, 3).limit(-1).map(x -> noted("m", x)).sum());

        // The compiler does not see these as a whole.
        IntStream part = IntStream.range(0, 5).filter(x -> x != 2);
        System.out.println(part.map(x -> x * x).sum() + " " + IntStream.range(0, 1000).parallel().map(x -> x * 2).filter(x -> x % 3 == 0).sum());
        attempt("twice", () -> { part.map(x -> x).sum(); return 0; });
        try (Stream<String> s = Stream.of("q").onClose(() -> System.out.println("closed"))) { System.out.println(s.map(x -> x + x).toList()); }
        long inCondition = 0;
        for (int i = 0; IntStream.range(0, i).sum() < 20 && i < 50; i++) inCondition += IntStream.range(0, i).filter(x -> x > 1).count();
        System.out.println(inCondition + " " + (list.stream().anyMatch(x -> x == 9) || list.stream().mapToInt(x -> x).max().getAsInt() == 5 ? "yes" : "no"));
    }
}
