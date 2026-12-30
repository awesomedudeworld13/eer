import java.math.BigDecimal;
import java.math.BigInteger;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.function.*;
import java.util.regex.*;
import java.util.stream.*;

/** Times everyday operations one by one, after Java had time to compile them. README.md says more. */
public class Main {
    interface Shape { double area(); }
    record Circle(double r) implements Shape { public double area() { return 3 * r * r; } }
    record Square(double a) implements Shape { public double area() { return a * a; } }
    record Box(double a, double b) implements Shape { public double area() { return a * b; } }
    record Point(int x, int y) {}
    record Person(String name, int age, double pay) {}
    enum Color { RED, GREEN, BLUE, BLACK }
    static class Node { int key; Node left, right; Node(int key) { this.key = key; } }
    static class Counter { private int n; synchronized void add() { n++; } int get() { return n; } }

    static String only = "";
    static int rounds = 15;

    static void time(String name, LongSupplier work) {
        if (!name.contains(only)) return;
        long best = Long.MAX_VALUE, result = 0, begin = System.nanoTime();
        for (int i = 0; i < rounds || (i < 200 && System.nanoTime() - begin < 400_000_000L); i++) {
            long start = System.nanoTime();
            result = work.getAsLong();
            best = Math.min(best, System.nanoTime() - start);
        }
        System.out.println(name + "|" + best / 1000 + "|" + result);
    }

    static double describe(Object o) {
        return switch (o) {
            case Circle c -> c.r();
            case Square(double a) -> a;
            case Box(double a, double b) when a > b -> a;
            default -> 1;
        };
    }
    static int depth(int n) { if (n == 0) throw new IllegalStateException("deep"); return depth(n - 1) + 1; }

    public static void main(String[] args) throws Exception {
        if (args.length > 0) only = args[0];
        lists(); maps(); texts(); numbers(); objects(); arrays(); streams(); threads(); files();
    }

    static void lists() {
        int n = 200_000;
        int[] keys = new int[n];
        Random random = new Random(1);
        for (int i = 0; i < n; i++) keys[i] = random.nextInt(1_000_000);
        List<Integer> list = new ArrayList<>();
        for (int k : keys) list.add(k);
        List<String> names = new ArrayList<>();
        for (int i = 0; i < 50_000; i++) names.add("name" + keys[i]);

        time("list: add", () -> { List<Integer> a = new ArrayList<>(); for (int k : keys) a.add(k); return a.size(); });
        time("list: get and set", () -> { for (int i = 0; i < n; i++) list.set(i, list.get(i) ^ 1); return list.get(7) | 1; });
        time("list: insert at the front", () -> { List<Integer> a = new ArrayList<>(); for (int i = 0; i < 20_000; i++) a.add(0, i); return a.get(5); });
        time("list: indexOf", () -> { long s = 0; for (int i = 0; i < 50; i++) s += list.indexOf(-i - 1); return s; });
        time("list: removeIf", () -> { List<Integer> a = new ArrayList<>(list); a.removeIf(x -> x % 3 == 0); return a.size() / 1000; });
        time("list: sort numbers", () -> { List<Integer> a = new ArrayList<>(list); Collections.sort(a); return a.get(0) | 1; });
        time("list: sort texts", () -> { List<String> a = new ArrayList<>(names); Collections.sort(a); return a.get(0).length(); });
        time("list: sort by a key", () -> { List<String> a = new ArrayList<>(names); a.sort(Comparator.comparing(String::length).thenComparing(Comparator.reverseOrder())); return a.get(0).length(); });
        time("linked list: add and remove", () -> { LinkedList<Integer> a = new LinkedList<>(); for (int k : keys) { a.addLast(k); if (a.size() > 100) a.removeFirst(); } return a.size(); });
        time("deque: queue", () -> { Deque<Integer> a = new ArrayDeque<>(); long s = 0; for (int k : keys) { a.addLast(k); if (a.size() > 100) s += a.pollFirst(); } return s; });
        time("deque: loop", () -> { Deque<Integer> a = new ArrayDeque<>(list); long s = 0; for (int j = 0; j < 10; j++) for (int x : a) s += x & 6; return s > 0 ? 1 : 0; });
        time("priority queue", () -> { PriorityQueue<Integer> a = new PriorityQueue<>(); for (int k : keys) a.add(k); long s = 0; while (!a.isEmpty()) s = s * 31 + a.poll(); return s; });
        time("priority queue: arrays and lambda", () -> { PriorityQueue<int[]> a = new PriorityQueue<>((x, y) -> Integer.compare(x[0], y[0])); for (int k : keys) a.add(new int[] {k, 1}); long s = 0; while (!a.isEmpty()) s = s * 31 + a.poll()[0]; return s; });
        time("bit set", () -> { BitSet b = new BitSet(1_000_000); for (int k : keys) b.set(k); long s = 0; for (int i = b.nextSetBit(0); i >= 0; i = b.nextSetBit(i + 1)) s += i; return s; });
    }

    static void maps() {
        int n = 200_000;
        int[] keys = new int[n];
        String[] words = new String[n];
        Random random = new Random(2);
        for (int i = 0; i < n; i++) { keys[i] = random.nextInt(100_000); words[i] = "w" + keys[i]; }
        Map<Integer, Integer> map = new HashMap<>();
        Map<String, Integer> texts = new HashMap<>();
        TreeMap<Integer, Integer> tree = new TreeMap<>();
        for (int i = 0; i < n; i++) { map.put(keys[i], i); texts.put(words[i], i); tree.put(keys[i], i); }

        time("hash map: put", () -> { Map<Integer, Integer> m = new HashMap<>(); for (int k : keys) m.put(k, k); return m.size(); });
        time("hash map: get", () -> { long s = 0; for (int k : keys) s += map.get(k); return s; });
        time("hash map: merge", () -> { Map<Integer, Integer> m = new HashMap<>(); for (int k : keys) m.merge(k, 1, Integer::sum); return m.size(); });
        time("hash map: computeIfAbsent lists", () -> { Map<Integer, List<Integer>> m = new HashMap<>(); for (int k : keys) m.computeIfAbsent(k % 1000, x -> new ArrayList<>()).add(k); return m.size(); });
        time("hash map: texts put", () -> { Map<String, Integer> m = new HashMap<>(); for (String w : words) m.put(w, 1); return m.size(); });
        time("hash map: texts get", () -> { long s = 0; for (String w : words) s += texts.get(w); return s; });
        time("hash map: records as keys", () -> { Map<Point, Integer> m = new HashMap<>(); for (int k : keys) m.merge(new Point(k % 300, k / 300), 1, Integer::sum); return m.size(); });
        time("hash map: loop", () -> { long s = 0; for (var e : map.entrySet()) s += e.getKey() ^ e.getValue(); return s; });
        time("hash set: add and contains", () -> { Set<Integer> a = new HashSet<>(); int s = 0; for (int k : keys) if (!a.add(k)) s++; for (int k : keys) if (a.contains(k + 1)) s++; return s; });
        time("tree map: put", () -> { TreeMap<Integer, Integer> m = new TreeMap<>(); for (int k : keys) m.put(k, k); return m.size(); });
        time("tree map: floor and ceiling", () -> { long s = 0; for (int k : keys) s += tree.floorKey(k + 1) + tree.ceilingKey(k); return s; });
        time("tree map: loop", () -> { long s = 0; for (var e : tree.entrySet()) s = s * 31 + e.getKey(); return s; });
        time("tree set: first and remove", () -> { TreeSet<Integer> a = new TreeSet<>(); for (int k : keys) a.add(k); long s = 0; while (!a.isEmpty()) s = s * 31 + a.pollFirst(); return s; });
        time("enum map", () -> { Map<Color, Integer> m = new EnumMap<>(Color.class); Color[] all = Color.values(); for (int k : keys) m.merge(all[k & 3], 1, Integer::sum); return m.get(Color.BLUE); });
    }

    static void texts() {
        StringBuilder made = new StringBuilder();
        Random random = new Random(3);
        for (int i = 0; i < 40_000; i++) made.append((char) ('a' + random.nextInt(26))).append(random.nextInt(1000)).append(i % 10 == 9 ? "\n" : i % 3 == 0 ? ", " : " ");
        String text = made.toString();
        String[] words = text.split("\\s+");
        String[] numbers = new String[50_000], decimals = new String[20_000];
        for (int i = 0; i < numbers.length; i++) numbers[i] = "" + (random.nextInt() >> (i % 20));
        for (int i = 0; i < decimals.length; i++) decimals[i] = "" + random.nextInt(100000) / 128.0;
        double[] values = new double[20_000];
        for (int i = 0; i < values.length; i++) values[i] = random.nextInt(1_000_000) / 1000.0;
        Pattern pattern = Pattern.compile("([a-z])(\\d+),");

        time("text: charAt loop", () -> { long s = 0; for (int i = 0; i < text.length(); i++) if (text.charAt(i) == 'e') s++; return s; });
        time("text: split at a character", () -> text.split(" ").length);
        time("text: split with a regex", () -> text.split("\\s+").length);
        time("text: substring", () -> { long s = 0; for (int i = 0; i + 8 < text.length(); i++) s += text.substring(i, i + 8).length(); return s; });
        time("text: indexOf", () -> { int c = 0; for (int i = text.indexOf("e1"); i >= 0; i = text.indexOf("e1", i + 1)) c++; return c; });
        time("text: contains", () -> { int c = 0; for (String w : words) if (w.contains("99")) c++; return c; });
        time("text: replace", () -> text.replace("a1", "<>").length());
        time("text: upper case", () -> text.toUpperCase().hashCode());
        time("text: trim and equals", () -> { int c = 0; for (String w : words) if (w.trim().equals("a1")) c++; return c; });
        time("text: + in a loop", () -> { String s = ""; for (int i = 0; i < 3000; i++) s += i; return s.length(); });
        time("text: + of parts", () -> { long s = 0; for (int i = 0; i < 50_000; i++) s += ("x" + i + ":" + (i * 2)).length(); return s; });
        time("text: StringBuilder numbers", () -> { StringBuilder b = new StringBuilder(); for (int i = 0; i < 200_000; i++) b.append(i).append(' '); return b.length(); });
        time("text: StringBuilder doubles", () -> { StringBuilder b = new StringBuilder(); for (double v : values) b.append(v).append(' '); return b.length(); });
        time("text: StringBuilder reverse", () -> new StringBuilder(text).reverse().toString().hashCode());
        time("text: join", () -> String.join("-", words).length());
        time("text: format", () -> { long s = 0; for (int i = 0; i < 10_000; i++) s += String.format("%05d %.2f %s", i, i / 7.0, "a").length(); return s; });
        time("text: parseInt", () -> { long s = 0; for (String t : numbers) s += Integer.parseInt(t); return s; });
        time("text: parseDouble", () -> { double s = 0; for (String t : decimals) s += Double.parseDouble(t); return (long) s; });
        time("text: compareTo", () -> { int c = 0; for (int i = 1; i < words.length; i++) if (words[i].compareTo(words[i - 1]) < 0) c++; return c; });
        time("text: toCharArray and new String", () -> { long s = 0; for (String w : words) { char[] a = w.toCharArray(); Arrays.sort(a); s += new String(a).hashCode(); } return s; });
        time("regex: find", () -> { Matcher m = pattern.matcher(text); long s = 0; while (m.find()) s += m.group(2).length(); return s; });
        time("regex: replaceAll", () -> text.replaceAll("\\d+", "#").length());
        time("regex: matches", () -> { int c = 0; Pattern p = Pattern.compile("[a-e]\\d{2}"); for (String w : words) if (p.matcher(w).matches()) c++; return c; });
    }

    static void numbers() {
        int n = 1_000_000;
        time("numbers: int arithmetic", () -> { int a = 1; for (int i = 0; i < 10 * n; i++) a = a * 31 + (i ^ (a >>> 3)); return a; });
        time("numbers: int division", () -> { int s = 0; for (int i = 1; i < n; i++) s += (s + 123456789) / i + i % 7; return s; });
        time("numbers: long remainder", () -> { long a = 1; for (int i = 1; i < n; i++) a = (a * 1_000_003 + i) % 1_000_000_007L; return a; });
        time("numbers: Math.sqrt and abs", () -> { double s = 0; for (int i = 0; i < n; i++) s += Math.sqrt(Math.abs(s - i)); return (long) s; });
        time("numbers: Math.sin and cos", () -> { double s = 0; for (int i = 0; i < n / 5; i++) s += Math.sin(i) * Math.cos(i); return (long) (s * 1000); });
        time("numbers: Math.pow", () -> { double s = 0; for (int i = 1; i < n / 5; i++) s += Math.pow(i, 0.7); return (long) (s / 1000); });
        time("numbers: Math.exp and log", () -> { double s = 0; for (int i = 1; i < n / 5; i++) s += Math.log(i) + Math.exp(-i % 10); return (long) (s / 1000); });
        time("numbers: Math.floorMod, max, min", () -> { long s = 0; for (int i = 0; i < n; i++) s += Math.floorMod(-i, 13) + Math.max(i, 500) - Math.min(i, 700); return s; });
        time("numbers: bit counts", () -> { long s = 0; for (int i = 0; i < n; i++) s += Integer.bitCount(i) + Long.numberOfTrailingZeros(i) + Integer.highestOneBit(i); return s; });
        time("numbers: Random", () -> { Random r = new Random(5); long s = 0; for (int i = 0; i < n; i++) s += r.nextInt(100); return s; });
        time("big: factorial of 2000", () -> { BigInteger f = BigInteger.ONE; for (int i = 2; i <= 2000; i++) f = f.multiply(BigInteger.valueOf(i)); return f.bitLength(); });
        time("big: fibonacci", () -> { BigInteger a = BigInteger.ZERO, b = BigInteger.ONE; for (int i = 0; i < 10_000; i++) { BigInteger c = a.add(b); a = b; b = c; } return a.bitLength(); });
        time("big: modPow", () -> { BigInteger p = BigInteger.ONE.shiftLeft(521).subtract(BigInteger.ONE), x = BigInteger.valueOf(3); for (int i = 0; i < 20; i++) x = x.modPow(p.shiftRight(1), p).add(BigInteger.TWO); return x.bitLength(); });
        time("big: toString", () -> BigInteger.valueOf(7).pow(10_000).toString().length());
        time("big: decimals", () -> { BigDecimal s = BigDecimal.ZERO; for (int i = 1; i < 50_000; i++) s = s.add(BigDecimal.valueOf(i, 2).multiply(BigDecimal.valueOf(3, 1))); return s.longValue(); });
    }

    static void objects() {
        Shape[] shapes = new Shape[100_000];
        for (int i = 0; i < shapes.length; i++) shapes[i] = i % 3 == 0 ? new Circle(i % 10) : i % 3 == 1 ? new Square(i % 7) : new Box(i % 5, 3);
        time("objects: interface calls", () -> { double s = 0; for (int k = 0; k < 10; k++) for (Shape x : shapes) s += x.area(); return (long) s; });
        time("objects: pattern switch", () -> { double s = 0; for (Shape x : shapes) s += describe(x); return (long) s; });
        time("objects: short-lived records", () -> { long s = 0; for (int i = 0; i < 1_000_000; i++) { Point p = new Point(i, i + 1); s += p.x() ^ p.y(); } return s; });
        time("objects: kept in an array", () -> { Point[] all = new Point[200_000]; for (int i = 0; i < all.length; i++) all[i] = new Point(i, -i); return all[77].y(); });
        time("objects: equals and hashCode", () -> { int c = 0; Point a = new Point(1, 2); for (int i = 0; i < 1_000_000; i++) { Point b = new Point(i & 3, 2); if (a.equals(b)) c += b.hashCode(); } return c; });
        time("objects: search tree", () -> {
            Random r = new Random(4);
            Node root = new Node(500_000);
            for (int i = 0; i < 100_000; i++) {
                int k = r.nextInt(1_000_000);
                Node at = root;
                while (true) {
                    if (k == at.key) break;
                    Node next = k < at.key ? at.left : at.right;
                    if (next == null) { if (k < at.key) at.left = new Node(k); else at.right = new Node(k); break; }
                    at = next;
                }
            }
            return root.left.key;
        });
        time("objects: boxed numbers", () -> { Integer s = 0; for (int i = 0; i < 1_000_000; i++) s += i & 7; return s; });
        time("objects: lambdas", () -> { IntUnaryOperator f = x -> x + 1; for (int i = 0; i < 6; i++) { int k = i; f = f.andThen(x -> x ^ k); } int s = 0; for (int i = 0; i < 300_000; i++) s += f.applyAsInt(i); return s; });
        time("exceptions: throw and catch", () -> { int c = 0; for (int i = 0; i < 10_000; i++) try { if (i >= 0) throw new IllegalArgumentException("x"); } catch (IllegalArgumentException e) { c++; } return c; });
        time("exceptions: through 20 calls", () -> { int c = 0; for (int i = 0; i < 2_000; i++) try { depth(20); } catch (IllegalStateException e) { c++; } return c; });
        time("exceptions: try without any", () -> { int c = 0; int[] a = new int[16]; for (int i = 0; i < 1_000_000; i++) try { a[i & 15] += i; } finally { c++; } return c + a[3]; });
    }

    static void arrays() {
        int n = 500_000;
        int[] numbers = new int[n];
        double[] reals = new double[n];
        long[] longs = new long[n];
        Random random = new Random(6);
        for (int i = 0; i < n; i++) { numbers[i] = random.nextInt(); reals[i] = random.nextDouble(); longs[i] = random.nextLong(); }
        int[] sorted = numbers.clone();
        Arrays.sort(sorted);
        int[][] grid = new int[1000][1000];
        time("array: sort ints", () -> { int[] a = numbers.clone(); Arrays.sort(a); return a[0]; });
        time("array: sort doubles", () -> { double[] a = reals.clone(); Arrays.sort(a); return (long) (a[n / 2] * 1e6); });
        time("array: sort longs", () -> { long[] a = longs.clone(); Arrays.sort(a); return a[0]; });
        time("array: sort sorted ints", () -> { int[] a = sorted.clone(); Arrays.sort(a); return a[0]; });
        time("array: sort arrays by lambda", () -> { int[][] a = new int[100_000][]; for (int i = 0; i < a.length; i++) a[i] = new int[] {numbers[i], i}; Arrays.sort(a, (x, y) -> Integer.compare(x[0], y[0])); return a[0][1]; });
        time("array: binarySearch", () -> { long s = 0; for (int i = 0; i < 200_000; i++) s += Arrays.binarySearch(sorted, numbers[i]); return s > 0 ? 1 : 0; });
        time("array: fill and copy", () -> { long s = 0; for (int i = 0; i < 20; i++) { int[] a = new int[n]; Arrays.fill(a, i); s += Arrays.copyOf(a, n + 1)[i]; } return s; });
        time("array: equals and hashCode", () -> { int[] a = numbers.clone(); return Arrays.equals(a, numbers) ? Arrays.hashCode(a) : 0; });
        time("array: grid by rows", () -> { long s = 0; for (int r = 0; r < 1000; r++) for (int c = 0; c < 1000; c++) { grid[r][c] = r ^ c; s += grid[r][c]; } return s; });
        time("array: grid by columns", () -> { long s = 0; for (int c = 0; c < 1000; c++) for (int r = 0; r < 1000; r++) s += grid[r][c] ^ c; return s & 1; });
        time("array: grid neighbours", () -> { long s = 0; int[] dr = {0, 1, 0, -1}, dc = {1, 0, -1, 0}; for (int r = 0; r < 1000; r++) for (int c = 0; c < 1000; c++) for (int d = 0; d < 4; d++) { int y = r + dr[d], x = c + dc[d]; if (y >= 0 && y < 1000 && x >= 0 && x < 1000) s += y ^ x; } return s; });
        time("array: maximum", () -> { int m = Integer.MIN_VALUE; for (int x : numbers) m = Math.max(m, x); return m; });
        time("array: prefix sums", () -> { long[] p = new long[n + 1]; for (int i = 0; i < n; i++) p[i + 1] = p[i] + numbers[i]; return p[n]; });
        time("array: breadth-first search", () -> {
            int size = 500; int[][] far = new int[size][size]; for (int[] row : far) Arrays.fill(row, -1);
            Deque<int[]> queue = new ArrayDeque<>(); queue.add(new int[] {0, 0}); far[0][0] = 0;
            int[] dr = {0, 1, 0, -1}, dc = {1, 0, -1, 0};
            while (!queue.isEmpty()) {
                int[] at = queue.poll();
                for (int d = 0; d < 4; d++) {
                    int r = at[0] + dr[d], c = at[1] + dc[d];
                    if (r < 0 || c < 0 || r >= size || c >= size || far[r][c] >= 0 || (r * 7 + c * 13) % 11 == 0) continue;
                    far[r][c] = far[at[0]][at[1]] + 1;
                    queue.add(new int[] {r, c});
                }
            }
            return far[size - 1][size - 1];
        });
    }

    static void streams() {
        int[] numbers = new int[1_000_000];
        List<Person> people = new ArrayList<>();
        for (int i = 0; i < numbers.length; i++) numbers[i] = i * 31 & 1023;
        for (int i = 0; i < 200_000; i++) people.add(new Person("n" + i % 500, i * 31 % 90, i % 777));
        time("stream: filter, map, sum", () -> Arrays.stream(numbers).filter(x -> x % 2 == 0).map(x -> x * 3).sum());
        time("stream: map, toList", () -> people.stream().map(p -> p.name()).toList().size());
        time("stream: groupingBy", () -> people.stream().collect(Collectors.groupingBy(p -> p.name(), Collectors.averagingDouble(p -> p.pay()))).size());
        time("stream: sorted", () -> people.stream().sorted(Comparator.comparingDouble(p -> p.pay())).limit(100).mapToInt(p -> p.age()).sum());
        time("stream: distinct, count", () -> people.stream().map(p -> p.age()).distinct().count());
        time("stream: joining", () -> people.stream().map(p -> p.name()).collect(Collectors.joining(",")).length());
        time("stream: flatMap", () -> IntStream.range(0, 1000).flatMap(i -> IntStream.range(0, i)).filter(x -> x % 7 == 0).count());
        time("stream: parallel sum", () -> Arrays.stream(numbers).parallel().map(x -> x * x % 1000).sum());
    }

    static void threads() throws Exception {
        time("threads: start and join", () -> { int[] done = new int[20]; Thread[] all = new Thread[20]; for (int i = 0; i < 20; i++) { int k = i; all[i] = new Thread(() -> done[k] = k); all[i].start(); } try { for (Thread t : all) t.join(); } catch (InterruptedException e) { } return Arrays.stream(done).sum(); });
        ExecutorService pool = Executors.newFixedThreadPool(4);
        time("threads: pool of small tasks", () -> { List<Future<Integer>> all = new ArrayList<>(); for (int i = 0; i < 5000; i++) { int k = i; all.add(pool.submit(() -> k & 3)); } int s = 0; try { for (var f : all) s += f.get(); } catch (Exception e) { } return s; });
        time("threads: synchronized, one thread", () -> { Counter c = new Counter(); for (int i = 0; i < 1_000_000; i++) c.add(); return c.get(); });
        time("threads: AtomicInteger", () -> { AtomicInteger c = new AtomicInteger(); for (int i = 0; i < 1_000_000; i++) c.incrementAndGet(); return c.get(); });
        time("threads: ConcurrentHashMap", () -> { Map<Integer, Integer> m = new ConcurrentHashMap<>(); for (int i = 0; i < 200_000; i++) m.merge(i & 1023, 1, Integer::sum); return m.size(); });
        pool.shutdown();
    }

    static void files() throws Exception {
        Path path = Files.createTempFile("operations", ".txt");
        StringBuilder b = new StringBuilder();
        for (int i = 0; i < 100_000; i++) b.append(i * 7919 % 100_003).append(' ').append(i).append('\n');
        String text = b.toString();
        Files.writeString(path, text);
        time("files: write a text", () -> { try { Files.writeString(path, text); } catch (Exception e) { return -1; } return text.length(); });
        time("files: read all lines", () -> { try { return Files.readAllLines(path).size(); } catch (Exception e) { return -1; } });
        time("files: BufferedReader and StringTokenizer", () -> { try (java.io.BufferedReader in = Files.newBufferedReader(path)) { long s = 0; for (String line = in.readLine(); line != null; line = in.readLine()) { StringTokenizer t = new StringTokenizer(line); s += Integer.parseInt(t.nextToken()) + Integer.parseInt(t.nextToken()); } return s; } catch (Exception e) { return -1; } });
        time("files: Scanner", () -> { try (Scanner in = new Scanner(path)) { long s = 0; while (in.hasNextInt()) s += in.nextInt(); return s; } catch (Exception e) { return -1; } });
        Files.delete(path);
    }
}
