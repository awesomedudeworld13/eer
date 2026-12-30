// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

// limit, skip, distinct and collect in chains that the compiler can turn into one loop.
public class limits_as_loops {
    record Item(String name, int size) {}
    static StringBuilder log = new StringBuilder();
    static int noted(String what, int x) { log.append(what).append(x).append(' '); return x; }
    static void show(Object result) { System.out.println(result + " | " + log); log.setLength(0); }
    static long count(int n) { log.append("n").append(n).append(' '); return n; }
    static void attempt(String name, Supplier<Object> work) {
        try { show(name + " " + work.get()); }
        catch (RuntimeException e) { show(name + " " + e.getClass().getSimpleName() + (e instanceof NullPointerException ? "" : " " + e.getMessage())); }
    }

    public static void main(String[] args) {
        int[] a = {5, 3, 5, 8, 3, 9, 1, 8};
        List<Integer> list = Arrays.stream(a).boxed().toList();
        // How many values are asked for.
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 3).limit(2).map(x -> noted("m", x)).toList());
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 100).limit(2).toList());
        show(list.stream().peek(x -> noted("p", x)).limit(0).toList());
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x != 5).skip(2).toList());
        show(list.stream().filter(x -> x != 5).skip(20).toList());
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 0).skip(1).limit(3).skip(1).toList());
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 0).limit(5).filter(x -> x < 6).limit(2).toList());
        show(list.stream().filter(x -> x > 0).limit(count(4)).skip(count(1)).map(x -> noted("m", x)).reduce(0, (x, y) -> x - y));
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 0).limit(3).anyMatch(x -> x == 3));
        show(list.stream().peek(x -> noted("p", x)).filter(x -> x > 0).limit(3).findFirst());
        show(Stream.iterate(1, x -> { noted("i", x); return x * 2; }).filter(x -> x > 3).limit(3).toList());
        show(IntStream.generate(() -> noted("g", 7)).limit(3).map(x -> x + 1).sum());
        show(IntStream.iterate(1, x -> x + 1).filter(x -> x % 3 == 0).skip(2).limit(4).boxed().collect(Collectors.toList()));

        // Each value once.
        show(list.stream().peek(x -> noted("p", x)).distinct().map(x -> noted("m", x)).toList());
        show(Arrays.stream(a).map(x -> x / 2).distinct().sum() + " " + Arrays.stream(a).distinct().count() + " " + Arrays.stream(a).distinct().limit(3).max());
        show(Stream.of("b", null, "a", "b", null).distinct().toList());
        show(DoubleStream.of(0.0, -0.0, Double.NaN, Double.NaN, 1).distinct().boxed().toList());
        show(Stream.of(new Item("x", 1), new Item("y", 1), new Item("x", 1)).distinct().map(Item::name).toList());
        show(list.stream().distinct().skip(1).filter(x -> x % 2 != 0).distinct().toList());

        // Counting: without a filter, the functions do not run.
        show(list.stream().filter(x -> x > 3).limit(3).count() + " " + list.stream().filter(x -> x > 3).skip(3).count());
        show(list.stream().peek(x -> noted("p", x)).map(x -> x + 1).count());

        // Collectors.
        List<Integer> own = list.stream().map(x -> x * 2).collect(Collectors.toList());
        own.add(1); own.add(0, 2); own.remove(3); own.sort(null);
        List<Integer> few = list.stream().filter(x -> x > 7).collect(Collectors.toList());
        few.add(4); few.addAll(own); Collections.reverse(few);
        List<Integer> nothing = list.stream().filter(x -> x > 70).collect(Collectors.toList());
        nothing.add(1);
        show(own + " " + few + " " + nothing);
        show(list.stream().filter(x -> x > 1).map(x -> "v" + x).collect(Collectors.joining(", ", "[", "]")) + Stream.of(1, 2).map(x -> "").collect(Collectors.joining()));
        show(new TreeMap<>(list.stream().peek(x -> noted("p", x)).collect(Collectors.groupingBy(x -> x % 3, Collectors.counting()))));
        show(list.stream().map(x -> x % 4).collect(Collectors.partitioningBy(x -> x > 1)) + " " + new TreeSet<>(list.stream().collect(Collectors.toSet())));
        show(list.stream().filter(x -> x > 3).collect(Collectors.toCollection(() -> new ArrayDeque<>())));
        show(list.stream().map(x -> x + 0.5).collect(Collectors.averagingDouble(x -> x)) + " " + list.stream().collect(Collectors.summingInt(x -> x)));
        Collector<Object, ?, Long> any = Collectors.counting();
        show(list.stream().filter(x -> x > 3).collect(any));
        Collector<Integer, int[], Integer> sum = Collector.of(() -> { noted("new", 0); return new int[1]; }, (s, x) -> s[0] += noted("add", x),
            (s, t) -> s, s -> noted("end", s[0]));
        show(list.stream().filter(x -> x > 7).collect(sum));
        show(list.stream().map(x -> x + 1).limit(2).collect(Collectors.collectingAndThen(Collectors.toList(), l -> l.size() + "" + l)));

        // Mistakes.
        attempt("negative limit", () -> list.stream().peek(x -> noted("p", x)).filter(x -> x > 0).limit(-1).toList());
        attempt("negative skip", () -> list.stream().filter(x -> noted("f", x) > 0).skip(-2).toList());
        attempt("same key", () -> list.stream().filter(x -> x > 3).collect(Collectors.toMap(x -> x, x -> "v")));
        attempt("fixed", () -> { list.stream().limit(2).toList().add(1); return 0; });
        attempt("null collector", () -> list.stream().filter(x -> noted("f", x) > 0).collect((Collector<Integer, Object, Object>) null) == null);
    }
}
