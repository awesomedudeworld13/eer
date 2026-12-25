// Lambdas called in hot loops. Each of the methods that take a lambda receives several different ones.

import java.util.function.DoubleUnaryOperator;
import java.util.function.IntBinaryOperator;
import java.util.function.IntPredicate;
import java.util.function.IntUnaryOperator;

/** How a loss changes with the prediction. */
interface Slope {
    double at(double actual, double predicted);
}

/** Lambdas on doubles, some of which capture numbers or other lambdas. */
class Curves {
    /** The area under f from 0 to 1. */
    static double integrate(DoubleUnaryOperator f, int steps) {
        double width = 1.0 / steps;
        double sum = 0;
        for (int i = 0; i < steps; i++) {
            sum += f.applyAsDouble((i + 0.5) * width);
        }
        return sum * width;
    }

    static DoubleUnaryOperator parabola(double a, double b, double c) {
        return x -> (a * x + b) * x + c;
    }

    static DoubleUnaryOperator derivative(DoubleUnaryOperator f) {
        double h = 1e-6;
        return x -> (f.applyAsDouble(x + h) - f.applyAsDouble(x - h)) / (2 * h);
    }

    static double circle(double x) {
        return Math.sqrt(1 - x * x);
    }

    static void run(int steps) {
        show("cube", integrate(x -> x * x * x, steps));
        show("bell", integrate(x -> 1 / (1 + x * x), steps));
        show("circle", integrate(Curves::circle, steps));
        show("parabola", integrate(parabola(3, -2, 5), steps));
        show("derivative", integrate(derivative(parabola(3, -2, 5)), steps));
        show("chain", integrate(parabola(1, 1, 1).andThen(x -> 1 / x), steps));
    }

    static void show(String name, double area) {
        System.out.println(name + ": " + (long) (area * 1e9));
    }
}

/** Lambdas on int arrays, some of which come out of an array of lambdas. */
class Numbers {
    static void update(int[] numbers, IntUnaryOperator change) {
        for (int i = 0; i < numbers.length; i++) {
            numbers[i] = change.applyAsInt(numbers[i]);
        }
    }

    static int count(int[] numbers, IntPredicate test) {
        int count = 0;
        for (int number : numbers) {
            if (test.test(number)) {
                count++;
            }
        }
        return count;
    }

    static int combine(int[] numbers, IntBinaryOperator operator) {
        int result = 0;
        for (int number : numbers) {
            result = operator.applyAsInt(result, number);
        }
        return result;
    }

    static void run(int rounds) {
        int[] numbers = new int[1000];
        for (int i = 0; i < numbers.length; i++) {
            numbers[i] = i;
        }
        int limit = 5000;
        IntUnaryOperator[] changes = {
            x -> x + 7,
            x -> x * 3 % 10007,
            x -> x ^ 21,
            x -> x < limit ? x + limit : x - limit,
        };

        long even = 0;
        long small = 0;
        long sum = 0;
        long largest = 0;
        long mixed = 0;
        for (int round = 0; round < rounds; round++) {
            update(numbers, changes[round % changes.length]);
            even += count(numbers, x -> x % 2 == 0);
            small += count(numbers, x -> x < limit);
            sum += combine(numbers, (a, b) -> a + b);
            largest += combine(numbers, Math::max);
            mixed += combine(numbers, (a, b) -> (a * 31 + b) % 1_000_003);
        }
        System.out.println("even: " + even + ", small: " + small);
        System.out.println("sum: " + sum + ", largest: " + largest + ", mixed: " + mixed);
    }
}

/** Lambdas that decide what a model learns. */
class Training {
    /** Fits a line through the points by gradient descent and prints it. */
    static void fit(String name, double[] x, double[] y, int rounds, Slope slope) {
        double weight = 0;
        double bias = 0;
        for (int round = 0; round < rounds; round++) {
            double weightSlope = 0;
            double biasSlope = 0;
            for (int i = 0; i < x.length; i++) {
                double push = slope.at(y[i], weight * x[i] + bias);
                weightSlope += push * x[i];
                biasSlope += push;
            }
            weight -= 0.1 * weightSlope / x.length;
            bias -= 0.1 * biasSlope / x.length;
        }
        System.out.println(name + ": weight " + (long) (weight * 1e6) + ", bias " + (long) (bias * 1e6));
    }

    static void run(int rounds) {
        double[] x = new double[1000];
        double[] y = new double[1000];
        for (int i = 0; i < x.length; i++) {
            x[i] = i / 1000.0;
            y[i] = 3 * x[i] + 1 + (i % 10 == 0 ? 5 : i % 7 / 10.0);
        }
        double limit = 0.5;
        double quantile = 0.25;
        fit("squared", x, y, rounds, (actual, predicted) -> predicted - actual);
        fit("absolute", x, y, rounds, (actual, predicted) -> predicted > actual ? 1 : -1);
        fit("huber", x, y, rounds,
            (actual, predicted) -> Math.max(-limit, Math.min(limit, predicted - actual)));
        fit("quantile", x, y, rounds,
            (actual, predicted) -> predicted > actual ? 1 - quantile : -quantile);
    }
}

class Main {
    public static void main(String[] args) {
        int size = args.length > 0 ? Integer.parseInt(args[0]) : 20_000;
        Curves.run(size * 500);
        Numbers.run(size);
        Training.run(size * 2);
    }
}
