// style: class
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.function.*;
import java.util.stream.*;

// Parallel streams give what the usual ones give, only sooner.
public class Main {
    static Stream<Integer> source(int kind, int n) {
        List<Integer> list = new ArrayList<>();
        for (int i = 0; i < n; i++) list.add(i * 7919 % 1009);
        return switch (kind) {
            case 0 -> list.stream();
            case 1 -> new LinkedList<>(list).stream();
            case 2 -> new TreeSet<>(list).stream();
            case 3 -> Arrays.stream(list.toArray(new Integer[0]), n / 4, n);
            case 4 -> IntStream.range(-5, n).boxed();
            case 5 -> LongStream.rangeClosed(3, n).mapToObj(x -> (int) x);
            case 6 -> Stream.iterate(1, x -> x * 31 % 1000003).limit(n);
            default -> Stream.concat(list.stream(), list.stream().map(x -> -x));
        };
    }
    static Stream<Integer> change(Stream<Integer> s, int kind) {
        return switch (kind) {
            case 0 -> s.map(x -> x * 3 + 1);
            case 1 -> s.filter(x -> x % 3 != 0);
            case 2 -> s.flatMap(x -> Stream.of(x, x + 1).limit(1 + Math.floorMod(x, 2)));
            case 3 -> s.sorted();
            case 4 -> s.distinct();
            case 5 -> s.limit(37);
            case 6 -> s.skip(5);
            case 7 -> s.takeWhile(x -> x < 900);
            case 8 -> s.dropWhile(x -> x < 500);
            case 9 -> s.sorted(Comparator.comparing(x -> x % 10));
            case 10 -> s.peek(x -> {});
            case 11 -> s.mapToInt(x -> x).mapToLong(x -> x * 5L).boxed().map(x -> (int) (long) x);
            default -> s.<Integer>mapMulti((x, out) -> { for (int i = 0; i < Math.floorMod(x, 3); i++) out.accept(x - i); });
        };
    }
    static String result(Stream<Integer> s, int kind) {
        return String.valueOf(switch (kind) {
            case 0 -> s.toList();
            case 1 -> s.reduce(0, (a, b) -> a + b);
            case 2 -> s.reduce((a, b) -> b);
            case 3 -> s.count();
            case 4 -> s.anyMatch(x -> x == 21) + " ";
            case 5 -> s.allMatch(x -> x > -3) + " ";
            case 6 -> s.findFirst();
            case 7 -> s.collect(Collectors.groupingBy(x -> x % 5, TreeMap::new, Collectors.counting()));
            case 8 -> s.map(String::valueOf).collect(Collectors.joining(","));
            case 9 -> s.mapToInt(x -> x).summaryStatistics();
            case 10 -> s.min(Comparator.comparing(x -> Math.floorMod(x, 100)));
            case 11 -> s.max(Comparator.comparing(x -> Math.floorMod(x, 100)));
            case 12 -> s.mapToLong(x -> x).sum();
            case 13 -> s.reduce("", (text, x) -> text + x, (a, b) -> a + b);
            case 14 -> s.collect(ArrayList::new, ArrayList::add, ArrayList::addAll);
            case 15 -> Arrays.toString(s.mapToInt(x -> x).toArray());
            case 16 -> s.noneMatch(x -> x < -100) + " ";
            default -> s.mapToDouble(x -> x).max();
        });
    }

    public static void main(String[] args) {
        Random random = new Random(8);
        long hash = 0;
        for (int round = 0; round < 3000; round++) {
            int kind = random.nextInt(8), n = random.nextInt(4) == 0 ? random.nextInt(4) : random.nextInt(500), end = random.nextInt(18), steps = random.nextInt(5), where = random.nextInt(6);
            Stream<Integer> a = source(kind, n), b = source(kind, n);
            StringBuilder how = new StringBuilder(kind + "(" + n + ")");
            for (int i = 0; i < steps; i++) {
                if (i == where) b = b.parallel();
                int step = random.nextInt(13);
                a = change(a, step);
                b = change(b, step);
                how.append(' ').append(step);
            }
            String usual = result(a, end), parallel = result(b.parallel(), end);
            if (!usual.equals(parallel)) System.out.println("different: " + how + " -> " + end + ": " + usual + " " + parallel);
            hash = hash * 31 + usual.hashCode();
        }
        System.out.println(hash);

        // Every value once, in any order.
        AtomicLong sum = new AtomicLong();
        Set<Integer> seen = ConcurrentHashMap.newKeySet();
        IntStream.range(0, 10000).parallel().forEach(x -> { sum.addAndGet(x); seen.add(x); });
        System.out.println(sum + " " + seen.size());
        List<Integer> ordered = new ArrayList<>();
        IntStream.range(0, 1000).parallel().map(x -> x * 2).forEachOrdered(ordered::add);
        System.out.println(ordered.equals(IntStream.range(0, 1000).map(x -> x * 2).boxed().toList()));
        System.out.println(List.of(1, 2).parallelStream().isParallel() + " " + List.of(1, 2).stream().isParallel() + " " + IntStream.range(0, 5).parallel().map(x -> x).sequential().isParallel());
        try {
            IntStream.range(0, 1000).parallel().forEach(x -> { if (x == 700) throw new IllegalStateException("x" + x); });
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
        System.out.println(IntStream.range(0, 20).parallel().map(x -> IntStream.range(0, 100).parallel().map(y -> x * y).sum()).sum());
        System.out.println(LongStream.rangeClosed(1, 3_000_000).parallel().filter(x -> x % 7 == 3).count());

        // Sorting with several threads. What is equal keeps its order, but in Java 21 not always.
        for (int n : new int[] {0, 1, 8191, 8192, 30001, 100000}) {
            Integer[] x = new Integer[n];
            int[] k = new int[n];
            double[] d = new double[n];
            for (int i = 0; i < n; i++) {
                x[i] = random.nextInt(100000);
                k[i] = random.nextInt();
                d[i] = i % 100 == 0 ? Double.NaN : random.nextGaussian();
            }
            Integer[] y = x.clone(), z = x.clone();
            int[] l = k.clone();
            double[] e = d.clone();
            Arrays.sort(x, Comparator.comparing(v -> v % 100));
            Arrays.parallelSort(y, Comparator.comparing(v -> v % 100));
            for (int i = 1; i < n; i++) if (y[i - 1] % 100 > y[i] % 100) System.out.println("wrong order");
            Arrays.sort(k, n / 5, n);
            Arrays.parallelSort(l, n / 5, n);
            Arrays.sort(d);
            Arrays.parallelSort(e);
            System.out.println( Arrays.equals(k, l) + " " + Arrays.equals(d, e) + " " + (z.length == n) + " " + Arrays.hashCode(x));
        }
    }
}
