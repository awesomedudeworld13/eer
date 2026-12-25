// style: class
// uses: DoubleStream.sum and average, which correct rounding errors (Kahan summation)
import java.util.*;
import java.util.stream.*;

// How Java 21 adds up the values of a DoubleStream (also in average, summaryStatistics, summingDouble, averagingDouble):
//     for each x: y = x - lost; next = sum + y; lost = (next - sum) - y; sum = next; plain += x
//     the result is sum - lost, or plain when that gives NaN and plain is infinite.
public class DoubleStreams {
    static double loop(double[] a) {
        double sum = 0;
        for (double x : a) sum += x;
        return sum;
    }

    public static void main(String[] args) {
        // sum() keeps track of what gets lost, so it can differ from a loop in the last digit.
        double[] tenths = {0.1, 0.2, 0.3};
        System.out.println(loop(tenths) + " " + Arrays.stream(tenths).sum() + " "
            + Arrays.stream(tenths).average().getAsDouble());
        System.out.println(Arrays.stream(tenths).reduce(0, (a, b) -> a + b) + " "
            + Arrays.stream(tenths).boxed().reduce(0.0, Double::sum));
        double[] many = new double[1000];
        Arrays.fill(many, 0.1);
        System.out.println(loop(many) + " " + Arrays.stream(many).sum() + " " + Arrays.stream(many).average().getAsDouble());
        double[] mixed = {1e16, 1, -1e16};
        System.out.println(loop(mixed) + " " + Arrays.stream(mixed).sum());
        System.out.println(IntStream.rangeClosed(1, 100).mapToDouble(i -> 1.0 / i).sum() + " "
            + loop(IntStream.rangeClosed(1, 100).mapToDouble(i -> 1.0 / i).toArray()));
        List<Double> prices = List.of(19.99, 5.01, 0.1, 0.2);
        System.out.println(prices.stream().mapToDouble(Double::doubleValue).sum() + " "
            + prices.stream().collect(Collectors.summingDouble(p -> p))
            + " " + prices.stream().collect(Collectors.averagingDouble(p -> p)) + " " + prices.stream().reduce(0.0, Double::sum));
        DoubleSummaryStatistics stats = prices.stream().mapToDouble(p -> p).summaryStatistics();
        System.out.println(stats.getSum() + " " + stats.getAverage() + " " + stats.getMin() + " " + stats.getMax() + " "
            + stats.getCount());

        System.out.println(DoubleStream.of(1, Double.NaN).sum() + " " + DoubleStream.of(1e308, 1e308).sum() + " "
            + DoubleStream.of(1.0 / 0, 5).sum() + " " + DoubleStream.of(1.0 / 0, -1.0 / 0).sum() + " "
            + DoubleStream.empty().sum());
        System.out.println(DoubleStream.of(3, Double.NaN, 1).max().getAsDouble() + " "
            + DoubleStream.of(0.0, -0.0).min().getAsDouble() + " "
            + DoubleStream.of(-1.5, 2.5).map(Math::abs).max().getAsDouble() + " " + DoubleStream.empty().average());
        System.out.println(DoubleStream.iterate(1, x -> x / 2).limit(5).boxed().toList() + " "
            + DoubleStream.of(2.9, 3.1).mapToLong(Math::round).boxed().toList());

        double[] x = {1, 2, 3, 4};
        double[] y = {2.1, 3.9, 6.2, 7.8};
        double mx = Arrays.stream(x).average().getAsDouble();
        double my = Arrays.stream(y).average().getAsDouble();
        double slope = IntStream.range(0, 4).mapToDouble(i -> (x[i] - mx) * (y[i] - my)).sum()
            / Arrays.stream(x).map(v -> (v - mx) * (v - mx)).sum();
        System.out.println(slope + " " + (my - slope * mx));
    }
}
