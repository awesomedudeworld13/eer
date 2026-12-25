// style: top-level
import java.util.*;
import java.util.function.*;

@FunctionalInterface
interface TriFunction<A, B, C, R> {
    R apply(A a, B b, C c);

    default <S> TriFunction<A, B, C, S> andThen(Function<R, S> after) {
        return (a, b, c) -> after.apply(apply(a, b, c));
    }
}

interface Operation {
    int run(int a, int b);

    default Operation then(Operation next) { return (a, b) -> next.run(run(a, b), b); }

    static Operation constant(int value) { return (a, b) -> value; }
}

// A rule either accepts a text or returns a complaint.
interface Rule {
    String check(String text);

    default boolean accepts(String text) { return check(text) == null; }

    default Rule and(Rule other) {
        return text -> {
            String complaint = check(text);
            return complaint != null ? complaint : other.check(text);
        };
    }

    static Rule minimum(int length) { return t -> t.length() >= length ? null : "shorter than " + length; }

    static Rule contains(char c) { return t -> t.indexOf(c) >= 0 ? null : "no " + c; }

    static Rule all(Rule... rules) {
        Rule result = t -> null;
        for (Rule r : rules) result = result.and(r);
        return result;
    }
}

interface Sequence {
    int at(int i);

    default Sequence plus(Sequence o) { return i -> at(i) + o.at(i); }

    default Sequence times(int factor) { return i -> factor * at(i); }

    default Sequence every(int step) { return i -> at(i * step); }

    default String first(int n) {
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < n; i++) sb.append(i > 0 ? "," : "").append(at(i));
        return sb.toString();
    }
}

interface Risky<T, E extends Exception> {
    T get() throws E;
}

interface Drawing {
    boolean inside(double x, double y);

    static Drawing circle(double cx, double cy, double r) {
        return (x, y) -> (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r;
    }

    static Drawing box(double x1, double y1, double x2, double y2) { return (x, y) -> x >= x1 && x <= x2 && y >= y1 && y <= y2; }

    default Drawing or(Drawing o) { return (x, y) -> inside(x, y) || o.inside(x, y); }

    default Drawing minus(Drawing o) { return (x, y) -> inside(x, y) && !o.inside(x, y); }

    default Drawing moved(double dx, double dy) { return (x, y) -> inside(x - dx, y - dy); }

    default void print(int width, int height) {
        for (int y = 0; y < height; y++) {
            StringBuilder row = new StringBuilder();
            for (int x = 0; x < width; x++) row.append(inside(x, y) ? '#' : '.');
            System.out.println(row);
        }
    }
}

interface Event {
    void happen(String what, int... values);
}

interface Transformer<T> extends Function<T, T> {
    default T applyTimes(int n, T start) {
        T t = start;
        for (int i = 0; i < n; i++) t = apply(t);
        return t;
    }
}

class Problem extends Exception {
    Problem(String m) { super(m); }
}

<T, E extends Exception> T orElse(Risky<T, E> action, T other) {
    try {
        return action.get();
    } catch (Exception e) {
        System.out.print("(" + e.getMessage() + ") ");
        return other;
    }
}

void main() throws Problem {
    TriFunction<Integer, Integer, Integer, Integer> volume = (a, b, c) -> a * b * c;
    TriFunction<String, Integer, Character, String> pad = (s, n, c) -> {
        while (s.length() < n) s = c + s;
        return s;
    };
    System.out.println(volume.apply(2, 3, 4) + " " + pad.apply("7", 3, '0') + " " + volume.andThen(v -> v / 5.0).apply(2, 3, 4));

    Operation add = (a, b) -> a + b;
    Operation multiply = (a, b) -> a * b;
    System.out.println(add.run(3, 4) + " " + add.then(multiply).run(3, 4) + " " + multiply.then(add).then(add).run(3, 4) + " "
        + add.then(Operation.constant(9)).run(1, 1));

    Rule password = Rule.all(Rule.minimum(6), Rule.contains('!'), t -> t.contains(" ") ? "has a space" : null);
    for (String s : new String[] {"abc", "abcdef", "abc def!", "abcdef!"}) {
        System.out.print(s + ": " + password.check(s) + " " + password.accepts(s) + "; ");
    }
    System.out.println();

    Sequence numbers = i -> i;
    Sequence squares = i -> i * i;
    System.out.println(numbers.first(5) + " | " + squares.plus(numbers.times(10)).first(5) + " | " + squares.every(3).first(4));
    System.out.println(squares.plus(squares).every(2).times(-1).first(3));

    Risky<Integer, NumberFormatException> number = () -> Integer.parseInt("x1");
    Risky<String, Problem> checked = () -> { throw new Problem("checked"); };
    Risky<String, Problem> fine = () -> "fine";
    System.out.println(orElse(number, -1) + " " + orElse(checked, "other") + " " + orElse(fine, "other") + " " + fine.get());

    Drawing.circle(4, 3, 3).minus(Drawing.circle(4, 3, 1)).or(Drawing.box(8, 0, 9, 6)).or(Drawing.box(0, 0, 1, 1).moved(11, 5))
        .print(13, 7);

    Event event = (what, values) -> System.out.print(what + values.length + " ");
    event.happen("none");
    event.happen("three", 1, 2, 3);
    System.out.println();

    Transformer<String> grow = s -> s + s.length();
    Transformer<Integer> collatz = n -> n % 2 == 0 ? n / 2 : 3 * n + 1;
    System.out.println(grow.applyTimes(4, "") + " " + collatz.applyTimes(10, 7) + " " + collatz.andThen(n -> -n).apply(3));

    // The same lambda text can become different interfaces.
    IntBinaryOperator standard = (a, b) -> a - b;
    Operation own = (a, b) -> a - b;
    Comparator<Integer> comparator = (a, b) -> a - b;
    Operation converted = standard::applyAsInt;
    System.out.println(standard.applyAsInt(5, 3) + " " + own.run(5, 3) + " " + comparator.compare(5, 3) + " "
        + converted.run(5, 3));
}
