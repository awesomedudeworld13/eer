// style: class
// uses: anonymous class
import java.util.*;
import java.util.function.*;

// Forms of lambdas, names inside them, and what `this` is.
public class LambdaScoping {
    private String name = "outer";
    private int x = 1;
    private final Supplier<String> asField = () -> "field sees " + name + this.x;
    private static final Function<Integer, Integer> TRIPLE = n -> 3 * n;

    interface Named {
        String get();
    }

    static class Holder {
        final String name;

        Holder(String name) { this.name = name; }

        @Override
        public String toString() { return "Holder " + name; }
    }

    String lambdaThis() {
        Named n = () -> this.name + " " + toString();
        return n.get();
    }

    String anonymousThis() {
        Named n = new Named() {
            private final String name = "anonymous";

            @Override
            public String get() { return this.name + " " + name + " " + LambdaScoping.this.name + " " + this; }

            @Override
            public String toString() { return "inner object"; }
        };
        return n.get();
    }

    // A parameter hides the field of the same name.
    int shadow() {
        IntUnaryOperator f = x -> x * 10 + this.x;
        return f.applyAsInt(5);
    }

    @Override
    public String toString() { return "outer object"; }

    static void twice(Consumer<String> c) {
        c.accept("a");
        c.accept("b");
    }

    static int apply(IntBinaryOperator f) { return f.applyAsInt(7, 2); }

    static <T> T with(T value, Consumer<T> action) {
        action.accept(value);
        return value;
    }

    static IntPredicate between(int low, int high) { return x -> low <= x && x <= high; }

    public static void main(String[] args) {
        LambdaScoping object = new LambdaScoping();
        object.x = 7;
        System.out.println(object.asField.get() + "; " + object.lambdaThis());
        System.out.println(object.anonymousThis());
        System.out.println(object.shadow() + " " + TRIPLE.apply(4));

        // All the ways to write the parameters
        System.out.println(apply((a, b) -> a - b) + " " + apply((int a, int b) -> a * b) + " " + apply((var a, var b) -> a % b)
            + " " + apply((final int a, int b) -> { return a / b; }));
        Function<String, String> bare = s -> s + 1;
        Function<String, String> brackets = (s) -> s + 2;
        Function<String, String> typed = (String s) -> s + 3;
        System.out.println(bare.apply("s") + brackets.apply("s") + typed.apply("s"));

        // The same parameter names again and again
        IntUnaryOperator f = n -> n + 1;
        IntUnaryOperator g = n -> n * 2;
        int n = f.applyAsInt(1) + g.applyAsInt(10);
        System.out.println(n);

        // An expression whose value is ignored
        List<String> list = new ArrayList<>();
        twice(s -> list.add(s));
        twice(list::add);
        twice(s -> list.set(0, list.get(0) + s));
        int[] count = {0};
        twice(s -> count[0]++);
        twice(s -> new Holder(s));
        System.out.println(list + " " + count[0]);

        // Loops, conditions, returns and local variables in a body
        Function<Integer, String> body = limit -> {
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < 10; i++) {
                if (i == limit) return sb.append("stopped").toString();
                if (i % 2 == 0) continue;
                sb.append(i);
            }
            int length = sb.length();
            return sb + " " + length;
        };
        System.out.println(body.apply(4) + ", " + body.apply(99));
        IntFunction<String> chooses = k -> switch (k) {
            case 0 -> "none";
            case 1 -> "one";
            default -> {
                String s = "";
                for (int i = 0; i < k; i++) s += "|";
                yield s;
            }
        };
        System.out.println(chooses.apply(0) + " " + chooses.apply(1) + " " + chooses.apply(4));
        Supplier<Integer> tries = () -> {
            try {
                return Integer.parseInt("nope");
            } catch (NumberFormatException e) {
                return -1;
            } finally {
                count[0] = 50;
            }
        };
        System.out.println(tries.get() + " " + count[0]);

        System.out.println(with(new StringBuilder("made"), sb -> sb.append(" and ").append("changed")));
        List<Integer> built = with(new ArrayList<Integer>(), l -> { for (int i = 0; i < 3; i++) l.add(i * i); });
        System.out.println(built);
        System.out.println(between(1, 5).test(5) + " " + between(1, 5).and(between(5, 9)).test(4));

        // As a condition's branches, in an array, returned at once
        boolean up = built.size() > 2;
        IntUnaryOperator move = up ? v -> v + 1 : v -> v - 1;
        Object asObject = (Runnable) () -> System.out.println("run through a cast");
        if (asObject instanceof Runnable r) r.run();
        System.out.println(move.applyAsInt(10) + " " + (asObject instanceof Supplier));
        Callback callback = new Callback();
        callback.set(v -> callback.total += v);
        callback.fire(5);
        callback.set(v -> {
            callback.total *= v;
            callback.set(null);
        });
        callback.fire(3);
        callback.fire(1000);
        System.out.println("total " + callback.total);
    }

    static class Callback {
        private IntConsumer action;
        int total = 0;

        void set(IntConsumer action) { this.action = action; }

        void fire(int v) { if (action != null) action.accept(v); }
    }
}
