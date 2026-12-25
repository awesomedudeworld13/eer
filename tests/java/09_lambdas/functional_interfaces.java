// style: class
import java.util.*;
import java.util.function.*;

// The general interfaces of java.util.function, each used in several ways.
public class FunctionalInterfaces {
    static int counter = 0;

    record Person(String name, int age) { }

    static void repeat(int times, Runnable action) { for (int i = 0; i < times; i++) action.run(); }

    static <T> List<T> generate(int n, Supplier<T> source) {
        List<T> result = new ArrayList<>();
        for (int i = 0; i < n; i++) result.add(source.get());
        return result;
    }

    static <T, R> List<R> map(List<T> list, Function<T, R> f) {
        List<R> result = new ArrayList<>();
        for (T t : list) result.add(f.apply(t));
        return result;
    }

    static <T> List<T> keep(List<T> list, Predicate<T> test) {
        List<T> result = new ArrayList<>();
        for (T t : list) if (test.test(t)) result.add(t);
        return result;
    }

    static <A, B, R> List<R> zip(List<A> a, List<B> b, BiFunction<A, B, R> f) {
        List<R> result = new ArrayList<>();
        for (int i = 0; i < Math.min(a.size(), b.size()); i++) result.add(f.apply(a.get(i), b.get(i)));
        return result;
    }

    static <T> T fold(List<T> list, T start, BinaryOperator<T> f) {
        T result = start;
        for (T t : list) result = f.apply(result, t);
        return result;
    }

    static String twice(UnaryOperator<String> f, String s) { return f.apply(f.apply(s)); }

    static <T> void each(List<T> list, Consumer<T> action) { for (T t : list) action.accept(t); }

    public static void main(String[] args) {
        Runnable hello = () -> System.out.print("hello ");
        repeat(3, hello);
        System.out.println();
        Runnable block = () -> {
            counter += 10;
            counter++;
        };
        block.run();
        repeat(2, () -> counter *= 2);
        Runnable nothing = () -> { };
        nothing.run();
        System.out.println("counter " + counter);

        Supplier<String> text = () -> "supplied";
        Supplier<Integer> next = () -> ++counter;
        System.out.println(text.get() + " " + next.get() + " " + next.get() + " " + text.get().length());
        System.out.println(generate(4, next) + " " + generate(2, () -> 'x') + " " + generate(0, text));
        Supplier<List<Integer>> lists = () -> new ArrayList<>();
        List<Integer> one = lists.get();
        one.add(1);
        System.out.println(one + " " + lists.get() + " " + (one == lists.get()));
        Supplier<Supplier<String>> nested = () -> () -> "inner";
        System.out.println(nested.get().get());

        Function<String, Integer> length = s -> s.length();
        Function<Integer, String> stars = n -> "*".repeat(n);
        Function<Integer, Double> half = n -> n / 2.0;
        Function<Person, String> describe = p -> {
            if (p.age() < 18) return p.name() + " (child)";
            return p.name();
        };
        System.out.println(length.apply("four") + " " + stars.apply(length.apply("abc")) + " " + half.apply(5));
        System.out.println(map(List.of(new Person("Ann", 30), new Person("Bob", 9)), describe));
        List<String> words = List.of("fig", "banana", "kiwi", "plum");
        System.out.println(map(words, length) + " " + map(map(words, length), stars) + " " + map(words, s -> s.charAt(0)));

        BiFunction<Integer, Integer, Double> divide = (a, b) -> (double) a / b;
        BiFunction<String, Integer, Character> at = (s, i) -> s.charAt(i);
        System.out.println(divide.apply(7, 2) + " " + at.apply("lambda", 3) + " "
            + zip(words, List.of(1, 2, 3), (s, n) -> s + n));
        System.out.println(zip(List.of(1, 2, 3), List.of(4, 5, 6), (a, b) -> a * b));

        StringBuilder sb = new StringBuilder();
        Consumer<String> append = s -> sb.append(s).append(';');
        append.accept("first");
        each(words, append);
        each(words, s -> sb.setLength(sb.length() - 1));
        BiConsumer<String, Integer> many = (s, n) -> { for (int i = 0; i < n; i++) sb.append(s); };
        many.accept("ab", 3);
        System.out.println(sb);

        Predicate<Integer> even = n -> n % 2 == 0;
        Predicate<String> isLong = s -> s.length() > 4;
        BiPredicate<String, Integer> hasLength = (s, n) -> s.length() == n;
        System.out.println(even.test(4) + " " + even.test(-3) + " " + isLong.test("short") + " " + hasLength.test("abc", 3));
        System.out.println(keep(List.of(1, 2, 3, 4, 5, 6), even) + " " + keep(words, isLong) + " "
            + keep(words, s -> true).size());

        UnaryOperator<String> quote = s -> "'" + s + "'";
        System.out.println(twice(quote, "q") + " " + twice(s -> s + s.length(), "") + " " + quote.apply(null));
        BinaryOperator<Integer> larger = (a, b) -> a > b ? a : b;
        System.out.println(larger.apply(3, 9) + " " + fold(List.of(4, 8, 2), 0, larger) + " " + fold(words, "", (a, b) -> b + a)
            + " " + fold(List.of(1, 2, 3, 4), 1, (a, b) -> a * b));
        BinaryOperator<String> shorter = BinaryOperator.minBy(Comparator.comparing(String::length));
        BinaryOperator<String> later = BinaryOperator.maxBy(Comparator.naturalOrder());
        System.out.println(fold(words, "mandarin", shorter) + " " + fold(words, "a", later));

        System.out.println(Function.<String>identity().apply("same") + " " + UnaryOperator.<Integer>identity().apply(7) + " "
            + Predicate.isEqual("a").test("a") + " " + Predicate.isEqual(null).test("a") + " "
            + Predicate.not(isLong).test("abc"));

        // A lambda is an object: it can be assigned, compared and be null.
        Runnable same = hello;
        Runnable none = null;
        System.out.println((same == hello) + " " + (none == null) + " " + (hello != null));
        try {
            none.run();
        } catch (NullPointerException e) {
            System.out.println("nothing to run");
        }
        UnaryOperator<String> operator = quote;
        Function<String, String> function = operator;
        System.out.println(function.apply("an operator is a function"));
    }
}
