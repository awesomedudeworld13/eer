// style: top-level
import java.util.*;
import java.util.stream.*;

boolean isPrime(int n) {
    return n > 1 && IntStream.rangeClosed(2, (int) Math.sqrt(n)).noneMatch(d -> n % d == 0);
}

void main() {
    System.out.println(IntStream.range(0, 5).sum() + " " + IntStream.rangeClosed(0, 5).sum() + " "
        + IntStream.range(5, 0).count() + " " + IntStream.rangeClosed(3, 3).count());
    IntStream.range(0, 4).forEach(i -> System.out.print(i * i + " "));
    IntStream.of(7, 7, 7).forEach(System.out::print);
    System.out.println();
    System.out.println(Arrays.toString(IntStream.rangeClosed(1, 6).map(i -> i * i).toArray()) + " "
        + Arrays.toString(IntStream.range(0, 20).filter(i -> i % 7 == 3).toArray()));

    int[] a = {4, -2, 9, 0, 9, -7};
    System.out.println(Arrays.stream(a).sum() + " " + Arrays.stream(a).min().getAsInt() + " " + Arrays.stream(a).max().getAsInt()
        + " " + Arrays.stream(a).average().getAsDouble() + " " + Arrays.stream(a).count());
    System.out.println(Arrays.stream(a).filter(x -> x > 0).sum() + " " + Arrays.stream(a).map(Math::abs).max().getAsInt() + " "
        + Arrays.stream(a, 1, 3).sum() + " " + Arrays.stream(a).boxed().toList());
    System.out.println(Arrays.stream(a).sorted().boxed().toList() + " " + Arrays.stream(a).distinct().boxed().toList() + " "
        + Arrays.toString(Arrays.stream(a).sorted().distinct().skip(1).limit(3).toArray()));
    int[] none = {};
    System.out.println(Arrays.stream(none).sum() + " " + Arrays.stream(none).max() + " " + Arrays.stream(none).average() + " "
        + Arrays.stream(none).average().orElse(-1) + " " + Arrays.stream(a).max());

    // int adds up with overflow, long has more room, average is worked out with long.
    int[] large = {Integer.MAX_VALUE, Integer.MAX_VALUE};
    System.out.println(Arrays.stream(large).sum() + " " + Arrays.stream(large).asLongStream().sum() + " "
        + Arrays.stream(large).average().getAsDouble() + " " + Arrays.stream(large).mapToLong(x -> x).sum());

    System.out.println(IntStream.rangeClosed(1, 5).mapToObj(i -> "#".repeat(i)).toList());
    System.out.println(IntStream.rangeClosed(1, 4).mapToDouble(i -> i / 2.0).sum() + " "
        + IntStream.of(1, 2).asDoubleStream().sum()
        + " " + IntStream.rangeClosed(1, 20).mapToLong(i -> i).reduce(1, (x, y) -> x * y));
    System.out.println(IntStream.rangeClosed(1, 5).reduce((x, y) -> x * y).getAsInt() + " "
        + IntStream.of(3, 5, 7).reduce(0, (x, y) -> x ^ y) + " " + IntStream.range(0, 0).reduce(Math::max).isPresent());
    System.out.println(IntStream.rangeClosed(2, 40).filter(this::isPrime).boxed().toList());
    System.out.println(IntStream.iterate(1, i -> i * 3).limit(8).sum() + " "
        + IntStream.iterate(100, i -> i > 0, i -> i / 3).boxed().toList());
    System.out.println(IntStream.concat(IntStream.of(1, 2), IntStream.range(8, 10)).boxed().toList());
    System.out.println(IntStream.range(0, 10).anyMatch(i -> i * i == 49) + " " + IntStream.range(0, 10).allMatch(i -> i < 9) + " "
        + IntStream.range(0, 10).findFirst().getAsInt());

    IntSummaryStatistics stats = Arrays.stream(a).summaryStatistics();
    System.out.println(stats.getCount() + " " + stats.getSum() + " " + stats.getMin() + " " + stats.getMax() + " "
        + stats.getAverage());

    System.out.println(LongStream.rangeClosed(1, 100_000).map(x -> x * x).sum() + " "
        + LongStream.of(3, 1L << 40).max().getAsLong());
    double[] d = {1.5, -0.5, 4};
    System.out.println(Arrays.stream(d).sum() + " " + Arrays.stream(d).max().getAsDouble() + " "
        + Arrays.stream(d).map(x -> x * 2).boxed().toList()
        + " " + DoubleStream.of(2.7, -2.7).mapToInt(x -> (int) x).boxed().toList());

    // An array for every row
    int[][] table = IntStream.rangeClosed(1, 3)
        .mapToObj(r -> IntStream.rangeClosed(1, 4).map(c -> r * c).toArray()).toArray(int[][]::new);
    System.out.println(Arrays.deepToString(table) + " " + Arrays.stream(table).mapToInt(row -> Arrays.stream(row).sum()).sum());
    System.out.println(IntStream.range(0, 4)
        .map(c -> Arrays.stream(table).mapToInt(row -> row[c]).max().getAsInt()).boxed().toList());
    List<Integer> digits = IntStream.iterate(90817, n -> n > 0, n -> n / 10).map(n -> n % 10).boxed().toList();
    System.out.println(digits + " " + digits.stream().mapToInt(Integer::intValue).sum());
}
