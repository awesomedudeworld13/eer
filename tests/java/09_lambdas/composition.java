// style: class
import java.util.*;
import java.util.function.*;

// andThen, compose, and, or, negate: what runs, and in which order.
public class Composition {
    static StringBuilder log = new StringBuilder();

    static <T> Predicate<T> logged(String name, boolean result) {
        return x -> {
            log.append(name).append(' ');
            return result;
        };
    }

    static Function<Integer, Integer> step(String name, Function<Integer, Integer> f) {
        return x -> {
            log.append(name).append(x).append(' ');
            return f.apply(x);
        };
    }

    static String takeLog() {
        String s = log.toString().trim();
        log.setLength(0);
        return s;
    }

    static <T> Function<T, T> pipeline(List<Function<T, T>> steps) {
        Function<T, T> result = Function.identity();
        for (Function<T, T> s : steps) result = result.andThen(s);
        return result;
    }

    public static void main(String[] args) {
        Function<Integer, Integer> twice = step("twice", x -> x * 2);
        Function<Integer, Integer> inc = step("inc", x -> x + 1);
        System.out.println(twice.andThen(inc).apply(5) + ": " + takeLog());
        System.out.println(twice.compose(inc).apply(5) + ": " + takeLog());
        System.out.println(twice.andThen(inc).andThen(twice).compose(inc).apply(1) + ": " + takeLog());
        Function<Integer, String> text = twice.andThen(x -> "<" + x + ">");
        Function<String, Integer> back = text.compose(String::length).andThen(String::length);
        System.out.println(text.apply(7) + " " + back.apply("hello"));
        takeLog();

        BiFunction<Integer, Integer, Integer> multiply = (a, b) -> a * b;
        System.out.println(multiply.andThen(inc).apply(6, 7) + " " + multiply.andThen(x -> x / 4.0).apply(3, 3));
        takeLog();

        // and / or stop as soon as the result is known.
        Predicate<String> yes = logged("yes", true);
        Predicate<String> no = logged("no", false);
        System.out.println(yes.and(no).test("") + ": " + takeLog());
        System.out.println(no.and(yes).test("") + ": " + takeLog());
        System.out.println(yes.or(no).test("") + ": " + takeLog());
        System.out.println(no.or(yes).test("") + ": " + takeLog());
        System.out.println(no.negate().and(yes.negate().or(no)).test("") + ": " + takeLog());
        // Combined from left to right, whatever the operators are.
        System.out.println(yes.or(no).and(no).test("") + ": " + takeLog());
        System.out.println(yes.or(no.and(no)).test("") + ": " + takeLog());

        Predicate<Integer> even = x -> x % 2 == 0;
        Predicate<Integer> large = x -> x > 10;
        for (int x : new int[] {4, 7, 12, 15}) {
            System.out.print(even.and(large).test(x) + "/" + even.or(large).test(x) + "/" + even.negate().and(large).test(x) + "/"
                + Predicate.not(even.or(large)).test(x) + " ");
        }
        System.out.println();
        BiPredicate<Integer, Integer> less = (a, b) -> a < b;
        BiPredicate<Integer, Integer> related = less.negate().and((a, b) -> a % b == 0);
        System.out.println(related.test(12, 4) + " " + related.test(4, 12) + " " + less.or(Integer::equals).test(4, 4));

        Consumer<List<Integer>> add = list -> list.add(list.size());
        Consumer<List<Integer>> clear = list -> list.clear();
        List<Integer> numbers = new ArrayList<>();
        add.andThen(add).andThen(add).accept(numbers);
        System.out.print(numbers + " ");
        clear.andThen(add).accept(numbers);
        System.out.println(numbers);
        Consumer<String> failing = s -> { throw new IllegalStateException("stop"); };
        Consumer<String> print = s -> System.out.print(s + " ");
        try {
            print.andThen(failing).andThen(print).accept("once");
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
        BiConsumer<String, Integer> name = (k, v) -> System.out.print(k + "=");
        name.andThen((k, v) -> System.out.println(v * v)).accept("square", 9);

        System.out.println(pipeline(List.of(twice, inc, twice)).apply(3) + ": " + takeLog());
        List<Function<String, String>> edits = List.of(String::trim, String::toUpperCase, s -> s.replace(' ', '_'), s -> s + "!");
        System.out.println("[" + pipeline(edits).apply("  to be  ") + "]");
        List<Function<Integer, Integer>> none = new ArrayList<>();
        System.out.println(pipeline(none).apply(42));

        // The parts are fixed when the functions are combined, not when they run.
        Function<Integer, Integer> f = x -> x + 1;
        Function<Integer, Integer> g = f.andThen(x -> x * 10);
        f = x -> x + 1000;
        System.out.println(g.apply(1) + " " + f.apply(1));

        UnaryOperator<Integer> negative = x -> -x;
        Function<Integer, Integer> absolute = negative.andThen(x -> x < 0 ? -x : x);
        System.out.println(absolute.apply(5) + " " + absolute.apply(-5));
        Supplier<Integer> lazy = () -> twice.andThen(inc).apply(20);
        System.out.print("[" + takeLog() + "] ");
        System.out.println(lazy.get() + ": " + takeLog());
    }
}
