// style: top-level
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

// Small tasks solved with streams

record Trade(String trader, int year, int amount) { }

record Reading(String sensor, double value) { }

List<String> topWords(String text, int n) {
    Map<String, Long> counts = Arrays.stream(text.toLowerCase().split(" "))
        .collect(Collectors.groupingBy(Function.identity(), Collectors.counting()));
    return counts.entrySet().stream()
        .sorted(Map.Entry.<String, Long>comparingByValue().reversed().thenComparing(Map.Entry.comparingByKey()))
        .limit(n).map(e -> e.getKey() + "=" + e.getValue()).toList();
}

String sortedLetters(String w) {
    return w.chars().sorted().mapToObj(c -> "" + (char) c).collect(Collectors.joining());
}

int[][] multiply(int[][] a, int[][] b) {
    return Arrays.stream(a)
        .map(row -> IntStream.range(0, b[0].length)
            .map(c -> IntStream.range(0, b.length).map(k -> row[k] * b[k][c]).sum()).toArray())
        .toArray(int[][]::new);
}

List<Integer> primesBelow(int limit) {
    boolean[] composite = new boolean[limit];
    return IntStream.range(2, limit).filter(n -> !composite[n]).peek(n -> {
        for (int m = 2 * n; m < limit; m += n) composite[m] = true;
    }).boxed().toList();
}

List<Double> movingAverage(int[] a, int width) {
    return IntStream.rangeClosed(0, a.length - width)
        .mapToObj(i -> Arrays.stream(a, i, i + width).average().getAsDouble()).toList();
}

String roman(int n) {
    int[] values = {1000, 900, 500, 400, 100, 90, 50, 40, 10, 9, 5, 4, 1};
    String[] letters = {"M", "CM", "D", "CD", "C", "XC", "L", "XL", "X", "IX", "V", "IV", "I"};
    int[] left = {n};
    return IntStream.range(0, values.length).mapToObj(i -> {
        String part = letters[i].repeat(left[0] / values[i]);
        left[0] %= values[i];
        return part;
    }).collect(Collectors.joining());
}

boolean perfect(int n) {
    return IntStream.rangeClosed(1, n / 2).filter(d -> n % d == 0).sum() == n;
}

long choose(int n, int k) {
    return LongStream.rangeClosed(1, k).reduce(1, (r, i) -> r * (n - k + i) / i);
}

void main() {
    System.out.println(topWords("The cat and the dog and the bird saw a cat", 4));
    TreeMap<String, List<String>> anagrams = Stream.of("listen", "silent", "enlist", "google", "elbow", "below")
        .collect(Collectors.groupingBy(this::sortedLetters, TreeMap::new, Collectors.toList()));
    System.out.println(anagrams.values());
    System.out.println(Arrays.deepToString(multiply(new int[][] {{1, 2}, {3, 4}}, new int[][] {{5, 6, 7}, {8, 9, 10}})));
    System.out.println(primesBelow(50));
    System.out.println(movingAverage(new int[] {1, 2, 6, 3, 10, 5}, 2) + " " + movingAverage(new int[] {4, 4, 7}, 3));
    System.out.println(IntStream.of(1994, 2024, 49).mapToObj(this::roman).toList());
    System.out.println(IntStream.rangeClosed(2, 500).filter(this::perfect).boxed().toList());

    List<Trade> trades = List.of(new Trade("ann", 2022, 300), new Trade("bob", 2023, 1000), new Trade("bob", 2022, 400),
        new Trade("cid", 2023, 710), new Trade("ann", 2023, 700), new Trade("ann", 2023, 950));
    System.out.println(trades.stream().filter(t -> t.year() == 2023).map(Trade::amount).sorted().toList());
    System.out.println(trades.stream().map(Trade::trader).distinct().sorted().collect(Collectors.joining(",")));
    Map<String, Map<Integer, Integer>> perTrader = trades.stream().collect(
        Collectors.groupingBy(Trade::trader, TreeMap::new,
            Collectors.groupingBy(Trade::year, TreeMap::new, Collectors.summingInt(Trade::amount))));
    System.out.println(perTrader);
    Map<Integer, Integer> perYear = trades.stream()
        .collect(Collectors.toMap(Trade::year, Trade::amount, Integer::max, TreeMap::new));
    System.out.println(perYear);

    List<Reading> readings = List.of(new Reading("a", 1.5), new Reading("b", 9), new Reading("a", 2.5), new Reading("b", 11),
        new Reading("c", 0));
    readings.stream()
        .collect(Collectors.groupingBy(Reading::sensor, TreeMap::new, Collectors.averagingDouble(Reading::value)))
        .forEach((sensor, average) -> System.out.print(sensor + " " + average + "; "));
    System.out.println();

    String[] rows = {"x.x", "...", "xx."};
    System.out.println(IntStream.range(0, 9).filter(i -> rows[i / 3].charAt(i % 3) == 'x')
        .mapToObj(i -> i / 3 + "" + i % 3).toList());
    System.out.println(Stream.of(5, 3, 1, 4).map("#"::repeat).collect(Collectors.joining("\n")));
    System.out.println(IntStream.rangeClosed(0, 6).mapToObj(k -> choose(6, k)).toList() + " " + choose(40, 20));
    int[] sorted = {1, 3, 4, 7, 10, 11};
    System.out.println(Arrays.stream(sorted).boxed()
        .flatMap(a -> Arrays.stream(sorted).filter(b -> a < b && (a + b) % 7 == 0).mapToObj(b -> a + "," + b)).toList());
}
