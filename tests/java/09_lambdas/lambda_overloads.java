// style: class
import java.util.*;
import java.util.function.*;

// Which method is meant when several take a lambda
public class LambdaOverloads {
    static int counter = 0;

    static String run(Runnable r) {
        r.run();
        return "Runnable";
    }

    static String run(Supplier<Integer> s) { return "Supplier " + s.get(); }

    static String count(Function<String, Integer> f) { return "Function " + f.apply("abc"); }
    static String count(BiFunction<String, String, Integer> f) { return "BiFunction " + f.apply("abc", "de"); }
    static String count(Supplier<Integer> f) { return "Supplier " + f.get(); }

    static String use(Consumer<String> c) {
        c.accept("used");
        return "Consumer";
    }

    static String use(Function<String, Object> f) { return "Function " + f.apply("used"); }

    static String number(ToIntFunction<String> f) { return "int " + f.applyAsInt("four"); }
    static String number(ToDoubleFunction<String> f) { return "double " + f.applyAsDouble("four"); }

    static String boxed(ToIntFunction<String> f) { return "primitive " + f.applyAsInt("x"); }
    static String boxed(Function<String, Integer> f) { return "boxed " + f.apply("x"); }

    static String any(Object o) { return "Object"; }
    static String any(Runnable r) { return "Runnable"; }

    static String mixed(String s, Runnable r) { return "text " + s; }
    static String mixed(int n, Runnable r) { return "number " + n; }

    static String more(Runnable... all) {
        for (Runnable r : all) r.run();
        return all.length + " actions";
    }

    static int hello() { return 5; }

    static void quiet() { counter += 1000; }

    interface IntMaker {
        int make();
    }

    interface TextMaker {
        String make();
    }

    static String make(IntMaker m) { return "int " + m.make(); }
    static String make(TextMaker m) { return "text " + m.make(); }

    public static void main(String[] args) {
        System.out.println(run(() -> { }));
        System.out.println(run(() -> 5));
        System.out.println(run(() -> { return 6; }));
        System.out.println(run(() -> { counter++; }));
        // This one fits both. The one that uses the value is preferred.
        System.out.println(run(() -> counter++) + ", counter " + counter);
        System.out.println(run(() -> { for (int i = 0; i < 3; i++) counter++; }) + ", counter " + counter);
        System.out.println(run((Runnable) () -> counter++) + ", counter " + counter);
        System.out.println(run(() -> quiet()) + ", counter " + counter);
        System.out.println(run(() -> hello()));
        System.out.println(run(() -> System.out.print("printing ")));

        // The number of parameters decides.
        System.out.println(count(s -> s.length()) + ", " + count((a, b) -> a.length() + b.length()) + ", " + count(() -> 1));

        System.out.println(use((String s) -> { counter = s.length(); }) + " " + counter);
        System.out.println(use((String s) -> s + "!"));
        System.out.println(use(s -> { return s.length(); }));

        // Explicit parameter types: the more special result wins.
        System.out.println(number((String s) -> s.length()) + ", " + number((String s) -> s.length() / 8.0) + ", "
            + number((ToDoubleFunction<String>) s -> 1));
        System.out.println(boxed((String s) -> s.length()) + ", " + boxed((String s) -> Integer.valueOf(7)));
        System.out.println(make(() -> 1) + ", " + make(() -> "one"));

        Runnable r = () -> { };
        System.out.println(any(r) + " " + any("text") + " " + any((Object) r) + " " + any(null));
        System.out.println(mixed("a", () -> { }) + ", " + mixed(1, () -> { }));
        System.out.println(more() + ", " + more(() -> System.out.print("x ")) + ", " + more(r, r, () -> { }));

        // The expected type reaches through conditions, returns and generic calls.
        Supplier<Function<Integer, Integer>> chosen = () -> counter > 3 ? a -> a + counter : a -> a;
        System.out.println(chosen.get().apply(10));
        List<Function<Integer, Integer>> list = new ArrayList<>(Arrays.asList(a -> a + 1, a -> a * a));
        list.add(a -> list.get(0).apply(a) * list.get(1).apply(a));
        System.out.println(list.get(2).apply(3));
        Optional<String> found = Optional.of("value").map(s -> s + s.length()).filter(s -> s.endsWith("5"));
        System.out.println(found.orElse("none") + " " + found.map(String::length).orElseGet(() -> -1) + " "
            + Optional.<String>empty().map(String::length).orElseGet(() -> -1));
    }
}
