// style: top-level
import java.util.*;
import java.util.function.*;

// Functions that take functions and return functions.

<A, B, C> Function<A, Function<B, C>> curry(BiFunction<A, B, C> f) {
    return a -> b -> f.apply(a, b);
}

<A, B, C> BiFunction<A, B, C> uncurry(Function<A, Function<B, C>> f) {
    return (a, b) -> f.apply(a).apply(b);
}

<A, B, C> BiFunction<B, A, C> flip(BiFunction<A, B, C> f) {
    return (b, a) -> f.apply(a, b);
}

<A, B, C> Function<B, C> bind(BiFunction<A, B, C> f, A first) {
    return b -> f.apply(first, b);
}

<T> UnaryOperator<T> power(UnaryOperator<T> f, int n) {
    return n == 0 ? x -> x : x -> f.apply(power(f, n - 1).apply(x));
}

<A, B> Function<A, B> memoize(Function<A, B> f) {
    Map<A, B> known = new HashMap<>();
    return a -> {
        if (!known.containsKey(a)) known.put(a, f.apply(a));
        return known.get(a);
    };
}

interface Recursive<A, B> {
    Function<A, B> apply(Recursive<A, B> self);
}

// Recursion without a name
<A, B> Function<A, B> fix(UnaryOperator<Function<A, B>> f) {
    Recursive<A, B> r = self -> f.apply(x -> self.apply(self).apply(x));
    return r.apply(r);
}

DoubleUnaryOperator newton(DoubleUnaryOperator f, DoubleUnaryOperator slope) {
    return x -> x - f.applyAsDouble(x) / slope.applyAsDouble(x);
}

double converge(DoubleUnaryOperator step, double start) {
    double x = start;
    while (true) {
        double next = step.applyAsDouble(x);
        if (Math.abs(next - x) < 1e-12) return next;
        x = next;
    }
}

Function<Double, Double> polynomial(double... coefficients) {
    return x -> {
        double y = 0;
        for (double c : coefficients) y = y * x + c;
        return y;
    };
}

int calls = 0;

int slowSquare(int x) {
    calls++;
    return x * x;
}

Function<Integer, Integer> factorial = null;

IntPredicate sieve(int limit) {
    IntPredicate prime = n -> n > 1;
    for (int p = 2; p <= limit; p++) {
        if (!prime.test(p)) continue;
        int q = p;
        prime = prime.and(n -> n == q || n % q != 0);
    }
    return prime;
}

void main() {
    Function<Integer, Function<Integer, Integer>> add = a -> b -> a + b;
    Function<Integer, Integer> addTen = add.apply(10);
    System.out.println(add.apply(3).apply(4) + " " + addTen.apply(5) + " " + addTen.andThen(addTen).apply(0));
    IntFunction<IntFunction<IntUnaryOperator>> volume = a -> b -> c -> a * b * c;
    System.out.println(volume.apply(2).apply(3).applyAsInt(4));

    BiFunction<String, Integer, String> repeat = (s, n) -> s.repeat(n);
    System.out.println(curry(repeat).apply("ab").apply(3) + " " + uncurry(curry(repeat)).apply("x", 2) + " "
        + flip(repeat).apply(3, "z") + " " + bind(repeat, "-=").apply(4) + " " + bind(flip(repeat), 2).apply("two"));

    System.out.println(power((Integer x) -> x * 2, 10).apply(1) + " " + power((String s) -> "(" + s + ")", 3).apply("x") + " "
        + power((Integer x) -> x + 1, 0).apply(7));

    Function<Integer, Integer> square = memoize(this::slowSquare);
    int sum = 0;
    for (int i = 0; i < 100; i++) sum += square.apply(i % 5);
    System.out.println(sum + " with " + calls + " calls");

    factorial = n -> n <= 1 ? 1 : n * factorial.apply(n - 1);
    System.out.println(factorial.apply(10));
    Function<Integer, Long> fibonacci = fix(self -> n -> n < 2 ? (long) n : self.apply(n - 1) + self.apply(n - 2));
    Function<String, String> reverse = fix(self -> s -> s.isEmpty() ? "" : self.apply(s.substring(1)) + s.charAt(0));
    System.out.println(fibonacci.apply(20) + " " + reverse.apply("recursion"));

    DoubleUnaryOperator root = newton(x -> x * x - 9, x -> 2 * x);
    System.out.printf("%.6f %.6f%n", converge(root, 1), converge(newton(x -> x * x * x - 10, x -> 3 * x * x), 2));
    System.out.println(polynomial(1, 0, -1).apply(3.0) + " " + polynomial(2).apply(100.0) + " " + polynomial().apply(1.0) + " "
        + polynomial(1, 1).andThen(polynomial(1, 0, 0)).apply(1.5));

    IntPredicate prime = sieve(10);
    StringBuilder primes = new StringBuilder();
    for (int i = 0; i < 60; i++) if (prime.test(i)) primes.append(i).append(' ');
    System.out.println(primes.toString().trim());

    // A list of functions, applied one after another and one inside another
    List<UnaryOperator<String>> marks = List.of(s -> s + "a", s -> s + s, s -> "[" + s + "]");
    String forwards = "x";
    for (UnaryOperator<String> f : marks) forwards = f.apply(forwards);
    String backwards = "x";
    for (int i = marks.size() - 1; i >= 0; i--) backwards = marks.get(i).apply(backwards);
    System.out.println(forwards + " " + backwards);

    Supplier<Supplier<Supplier<Integer>>> deep = () -> () -> () -> 3;
    System.out.println(deep.get().get().get());
    System.out.println(((Function<Integer, Integer>) x -> x * x).apply(12) + " " + ((IntSupplier) () -> 5).getAsInt());
    ((Supplier<Runnable>) () -> () -> System.out.println("called")).get().run();
    BinaryOperator<Function<Integer, Integer>> compose = (f, g) -> x -> f.apply(g.apply(x));
    System.out.println(compose.apply(x -> x + 1, x -> x * 10).apply(4) + " " + compose.apply(x -> x * 10, x -> x + 1).apply(4));
}
