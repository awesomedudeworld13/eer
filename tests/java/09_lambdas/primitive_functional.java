// style: class
import java.util.Arrays;
import java.util.function.*;

// The interfaces that work on int, long, double and boolean without boxing.
public class PrimitiveFunctional {
    static int reduce(int[] a, int start, IntBinaryOperator op) {
        int result = start;
        for (int x : a) result = op.applyAsInt(result, x);
        return result;
    }

    static int[] table(int n, IntUnaryOperator f) {
        int[] result = new int[n];
        for (int i = 0; i < n; i++) result[i] = f.applyAsInt(i);
        return result;
    }

    static int count(int[] a, IntPredicate test) {
        int n = 0;
        for (int x : a) if (test.test(x)) n++;
        return n;
    }

    static double integrate(DoubleUnaryOperator f, double from, double to, int steps) {
        double width = (to - from) / steps;
        double sum = 0;
        for (int i = 0; i < steps; i++) sum += f.applyAsDouble(from + (i + 0.5) * width);
        return sum * width;
    }

    static double root(DoubleUnaryOperator f, double low, double high) {
        while (high - low > 1e-9) {
            double middle = (low + high) / 2;
            if (f.applyAsDouble(low) * f.applyAsDouble(middle) <= 0) high = middle;
            else low = middle;
        }
        return (low + high) / 2;
    }

    static DoubleUnaryOperator derivative(DoubleUnaryOperator f) {
        double h = 1.0 / 1024;
        return x -> (f.applyAsDouble(x + h) - f.applyAsDouble(x - h)) / (2 * h);
    }

    static long iterate(LongUnaryOperator f, long start, int times) {
        long x = start;
        for (int i = 0; i < times; i++) x = f.applyAsLong(x);
        return x;
    }

    public static void main(String[] args) {
        int[] a = {3, -1, 4, 1, -5, 9};
        System.out.println(reduce(a, 0, (x, y) -> x + y) + " " + reduce(a, 1, (x, y) -> x * y) + " "
            + reduce(a, Integer.MIN_VALUE, Math::max) + " " + reduce(a, 0, (x, y) -> x ^ y));
        System.out.println(Arrays.toString(table(6, i -> i * i)) + " " + Arrays.toString(table(5, i -> i % 2 == 0 ? i : -i)));
        System.out.println(count(a, x -> x < 0) + " " + count(a, x -> x % 2 != 0) + " " + count(a, x -> true));

        IntUnaryOperator twice = x -> x * 2;
        IntUnaryOperator plusOne = x -> x + 1;
        System.out.println(twice.andThen(plusOne).applyAsInt(5) + " " + twice.compose(plusOne).applyAsInt(5) + " "
            + IntUnaryOperator.identity().applyAsInt(8) + " " + twice.applyAsInt(Integer.MAX_VALUE));
        IntPredicate positive = x -> x > 0;
        IntPredicate small = x -> x < 5;
        System.out.println(count(a, positive.and(small)) + " " + count(a, positive.or(small)) + " "
            + count(a, positive.negate()));

        System.out.println(integrate(x -> x, 0, 4, 4) + " " + integrate(x -> 3 * x * x, 0, 1, 2) + " "
            + integrate(x -> 1, -1, 1, 8));
        System.out.printf("%.6f %.6f%n", root(x -> x * x - 2, 0, 2), root(x -> x * x * x - x - 1, 1, 2));
        DoubleUnaryOperator cube = x -> x * x * x;
        System.out.printf("%.3f %.3f%n", derivative(cube).applyAsDouble(2), derivative(derivative(cube)).applyAsDouble(2));
        DoubleUnaryOperator chain = cube.andThen(x -> x + 1).andThen(Math::sqrt);
        System.out.println(chain.applyAsDouble(2) + " " + cube.compose((double x) -> x / 2).applyAsDouble(3));
        DoubleBinaryOperator hypotenuse = (x, y) -> Math.sqrt(x * x + y * y);
        System.out.println(hypotenuse.applyAsDouble(3, 4));
        DoublePredicate finite = x -> x - x == 0;
        System.out.println(finite.test(1e308) + " " + finite.test(1.0 / 0) + " " + finite.negate().test(0.0 / 0));

        System.out.println(iterate(x -> x * 3 + 1, 1, 30) + " " + iterate(x -> x << 1, 1, 63));
        LongBinaryOperator gcd = (x, y) -> {
            while (y != 0) {
                long t = x % y;
                x = y;
                y = t;
            }
            return x;
        };
        LongPredicate big = x -> x > Integer.MAX_VALUE;
        System.out.println(gcd.applyAsLong(1L << 40, 3L << 35) + " " + big.test(1L << 31) + " " + big.test(1));

        // Suppliers and consumers
        int[] state = {0};
        IntSupplier next = () -> state[0] += 3;
        BooleanSupplier done = () -> state[0] > 10;
        while (!done.getAsBoolean()) System.out.print(next.getAsInt() + " ");
        DoubleSupplier half = () -> state[0] / 2.0;
        LongSupplier wide = () -> state[0] * 10_000_000_000L;
        System.out.println("| " + half.getAsDouble() + " " + wide.getAsLong());
        StringBuilder sb = new StringBuilder();
        IntConsumer digits = x -> sb.append(x).append(' ');
        IntConsumer both = digits.andThen(x -> sb.append(x * x).append(' '));
        both.accept(3);
        both.accept(4);
        DoubleConsumer decimals = x -> sb.append(x).append(' ');
        decimals.accept(1);
        LongConsumer longs = x -> sb.append(x + 1);
        longs.accept(Integer.MAX_VALUE);
        ObjIntConsumer<StringBuilder> times = (b, n) -> b.append("!".repeat(n));
        times.accept(sb, 3);
        System.out.println(sb);

        // From one type to another
        IntFunction<String> stars = n -> "*".repeat(n);
        ToIntFunction<String> length = s -> s.length();
        ToDoubleFunction<String> parse = s -> Double.parseDouble(s);
        ToLongFunction<Integer> square = n -> (long) n * n;
        System.out.println(stars.apply(3) + " " + length.applyAsInt("seven") + " " + parse.applyAsDouble("2.50") + " "
            + square.applyAsLong(100_000));
        IntToDoubleFunction third = n -> n / 3.0;
        IntToLongFunction shifted = n -> 1L << n;
        DoubleToIntFunction round = x -> (int) (x + 0.5);
        DoubleToLongFunction down = x -> (long) x;
        LongToIntFunction low = x -> (int) x;
        LongToDoubleFunction tenth = x -> x / 10.0;
        System.out.println(third.applyAsDouble(2) + " " + shifted.applyAsLong(40) + " " + round.applyAsInt(2.5) + " "
            + down.applyAsLong(-1e10) + " " + low.applyAsInt((1L << 32) + 5) + " " + tenth.applyAsDouble(15));
        DoubleFunction<String> money = x -> String.format("%.2f", x);
        LongFunction<Integer> bits = x -> Long.bitCount(x);
        System.out.println(money.apply(3) + " " + bits.apply(-1L));
        ToIntBiFunction<String, String> common = (s, t) -> {
            int n = 0;
            while (n < s.length() && n < t.length() && s.charAt(n) == t.charAt(n)) n++;
            return n;
        };
        ToDoubleBiFunction<Integer, Integer> ratio = (x, y) -> 1.0 * x / y;
        System.out.println(common.applyAsInt("interval", "internet") + " " + ratio.applyAsDouble(3, 8));

        // The result of a lambda is widened when that is allowed.
        DoubleUnaryOperator constant = x -> 7;
        DoubleSupplier character = () -> 'a';
        LongUnaryOperator fromInt = x -> 5 / 2;
        System.out.println(constant.applyAsDouble(0) + " " + character.getAsDouble() + " " + fromInt.applyAsLong(0));
    }
}
