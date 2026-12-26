// style: class
import java.io.*;
import java.math.*;
import java.nio.file.*;
import java.text.DecimalFormat;
import java.util.*;
import java.util.function.*;
import java.util.regex.*;
import java.util.stream.*;

// Smaller classes and rarer methods of the library.
public class Main {
    interface Action { Object run() throws Exception; }
    static void attempt(Action action) {
        try {
            Object o = action.run();
            System.out.println(o instanceof Object[] a ? Arrays.toString(a) : o);
        } catch (Exception e) {
            System.out.println(e.getClass().getSimpleName() + ": " + e.getMessage());
        }
    }

    static void base64() {
        Random random = new Random(1);
        long hash = 0;
        for (int i = 0; i < 200; i++) {
            byte[] bytes = new byte[i];
            random.nextBytes(bytes);
            String a = Base64.getEncoder().encodeToString(bytes), b = Base64.getUrlEncoder().withoutPadding().encodeToString(bytes);
            String c = Base64.getMimeEncoder().encodeToString(bytes);
            hash = hash * 31 + a.hashCode() + b.hashCode() * 7 + c.hashCode() * 3;
            if (!Arrays.equals(bytes, Base64.getDecoder().decode(a)) || !Arrays.equals(bytes, Base64.getUrlDecoder().decode(b))
                || !Arrays.equals(bytes, Base64.getMimeDecoder().decode(c))) System.out.println("wrong " + i);
        }
        System.out.println(hash);
        for (String text : new String[] {"", "YQ==", "YQ", "YWI=", "YWI", "YWJj", "Y", "YQ=", "Y*==", "YWJj=", "YQ==x", "-_-_"}) {
            attempt(() -> text + " " + new String(Base64.getDecoder().decode(text)));
        }
    }

    static void uuid() {
        UUID a = UUID.fromString("123e4567-e89b-12d3-a456-426614174000"), b = new UUID(5, -7);
        System.out.println(a + " " + b + " " + a.hashCode() + " " + a.compareTo(b) + " " + a.version() + " " + a.variant() + " " + a.equals(UUID.fromString(a.toString())));
        UUID c = UUID.randomUUID();
        System.out.println(c.version() + " " + c.variant() + " " + c.toString().length() + " " + c.equals(UUID.randomUUID()));
        attempt(() -> UUID.fromString("1-2-3-4-5"));
        attempt(() -> UUID.fromString("1-2-3"));
    }

    static void decimalFormat() {
        double[] numbers = {0, 1, -1, 0.5, 1.5, 2.5, 0.125, 1234.5678, -1234567.891, 0.001, 99.995, 1e10, -0.004, 0.1 + 0.2, Double.NaN, Double.POSITIVE_INFINITY, 1e-10, 123456789};
        for (String pattern : new String[] {"0", "0.00", "#.##", "#,##0.00", "#,###", "000.0", "#%", "0.0%", "$#,##0.00", "#,##0.00 kg", "0.###", "0.00;(0.00)", "'#'0", "#.00", "#,##0.###", "00", ".00"}) {
            DecimalFormat f = new DecimalFormat(pattern);
            StringBuilder line = new StringBuilder(pattern + ":");
            for (double n : numbers) line.append(' ').append(f.format(n));
            line.append(' ').append(f.format(-42L)).append(' ').append(f.format(new BigDecimal("12345678901234567890.125")));
            System.out.println(line);
        }
        DecimalFormat f = new DecimalFormat("0.0");
        f.setRoundingMode(RoundingMode.HALF_UP);
        System.out.println(f.format(0.25) + " " + f.format(-0.25));
        f.setMaximumFractionDigits(3);
        System.out.println(f.format(1.23456) + " " + f.format(1));
    }

    static void arrays() {
        Integer[] a = {5, 3, 1, 4};
        int[] n = {5, 3, 1, 4, 1, 5}, m = {3, 1, 4};
        Arrays.parallelSort(a, Comparator.reverseOrder());
        System.out.println(Arrays.toString(a) + " " + Arrays.binarySearch(a, 1, 4, 3, Comparator.reverseOrder()));
        Arrays.parallelPrefix(n, (x, y) -> x + y);
        System.out.println(Arrays.toString(n));
        Arrays.parallelSetAll(n, i -> i * i);
        System.out.println(Arrays.toString(n) + " " + Arrays.mismatch(n, 1, 4, m, 0, 3) + " " + Arrays.compare(n, 0, 2, m, 0, 2) + " " + Arrays.equals(n, 1, 2, m, 1, 2));
        attempt(() -> Arrays.equals(n, 1, 9, m, 1, 2));
        System.out.println(Objects.deepEquals(new int[][] {{1}, {2}}, new int[][] {{1}, {2}}) + " " + Objects.deepEquals("a", "b"));
    }

    static void collections() {
        Enumeration<String> e = Collections.enumeration(List.of("a", "b"));
        while (e.hasMoreElements()) System.out.print(e.nextElement() + " ");
        System.out.println(Collections.list(Collections.enumeration(List.of(1, 2))) + " " + Collections.emptyIterator().hasNext());
        Set<String> set = Collections.newSetFromMap(new TreeMap<>());
        System.out.println(set.add("b") + " " + set.add("a") + " " + set.add("b") + " " + set + " " + set.contains("a") + " " + set.remove("a") + " " + set);
        Queue<Integer> stack = Collections.asLifoQueue(new ArrayDeque<>());
        stack.add(1);
        stack.offer(2);
        System.out.println(stack + " " + stack.poll() + " " + stack.peek() + " " + stack.size());
        Vector<Integer> v = new Vector<>(List.of(1, 2, 3, 2));
        System.out.println(v.indexOf(2, 2) + " " + v.lastIndexOf(2, 2) + " " + v.indexOf(1, 1));
        v.setSize(2);
        System.out.println(v);
        v.setSize(3);
        System.out.println(v);
        Hashtable<String, Integer> table = new Hashtable<>();
        table.put("x", 1);
        System.out.println(table.contains(1) + " " + table.contains(2) + " " + table.keys().nextElement() + " " + table.elements().nextElement());
        BitSet bits = BitSet.valueOf(new byte[] {5, 0, -128});
        System.out.println(bits + " " + bits.stream().sum() + " " + Arrays.toString(bits.toByteArray()) + " " + BitSet.valueOf(new long[] {3}));
    }

    static void text() {
        System.out.println("abc".transform(s -> s + s) + " " + "a".transform(String::length));
        System.out.println(Arrays.toString("a1b22c".splitWithDelimiters("\\d+", 0)) + Arrays.toString("a,b,c".splitWithDelimiters(",", 2)));
        System.out.println(Pattern.compile("\\w+").matcher("one two three").results().map(MatchResult::group).collect(Collectors.toList()));
        System.out.println(Pattern.compile(",").splitAsStream("a,b").toList());
        System.out.println(Stream.of(1, 2).flatMapToLong(x -> LongStream.of(x, x * 10L)).sum());
        System.out.println(Stream.of("a", "bb", "c").collect(Collectors.toUnmodifiableMap(String::length, s -> s, (x, y) -> x + y)));
        Scanner in = new Scanner("ff 12 123456789012345678901234567890 1.50 x9 rest of it");
        System.out.println(in.nextInt(16) + " " + in.nextByte() + " " + in.nextBigInteger() + " " + in.nextBigDecimal() + " " + in.next("x\\d") + " " + in.tokens().toList());
        attempt(() -> new Scanner("abc").next("\\d"));
        StringWriter out = new StringWriter();
        new IllegalStateException("oh").printStackTrace(new PrintWriter(out, true));
        System.out.println(out.toString().contains("IllegalStateException: oh"));
    }

    static void properties() throws IOException {
        Properties p = new Properties();
        p.load(new StringReader("# comment\n! another\nname = Ann Lee\nage:7\n path\\ one   C:\\\\dir\\n\nlong = a, \\\n   b, \\\n   c\nempty\n u = \\u0041\\t|\n"));
        for (String name : new TreeSet<>(p.stringPropertyNames())) System.out.println("<" + name + "> <" + p.getProperty(name) + ">");
        System.out.println(p.getProperty("none") + " " + p.getProperty("none", "x") + " " + p.size());
        Properties q = new Properties(p);
        q.setProperty("age", "8");
        System.out.println(q.getProperty("age") + " " + q.getProperty("name") + " " + q.size() + " " + q.stringPropertyNames().size());
        Properties one = new Properties();
        one.setProperty("a key", " x=\ty\\");
        StringWriter out = new StringWriter();
        one.store(out, "hi");
        String[] lines = out.toString().split("\n");
        System.out.println(lines[0] + " " + lines[2] + " " + lines.length);
        Properties back = new Properties();
        back.load(new StringReader(out.toString()));
        System.out.println(back.equals(one) + " " + back);
        System.out.println(System.setProperty("my.setting", "1") + " " + System.getProperty("my.setting") + " " + System.clearProperty("my.setting") + " " + System.getProperty("my.setting"));
        System.out.println(System.getenv().containsKey("PATH") + " " + System.getenv().get("PATH").equals(System.getenv("PATH")));
    }

    static void files() throws IOException {
        Path folder = Files.createTempDirectory("test"), a = folder.resolve("a.txt"), b = folder.resolve("b.txt"), sub = folder.resolve("sub");
        Files.writeString(a, "hello");
        Files.writeString(b, "help");
        try { Files.copy(a, b); } catch (FileAlreadyExistsException e) { System.out.println("exists"); }
        System.out.println(Files.mismatch(a, b) + " " + Files.isSameFile(a, folder.resolve("./a.txt")));
        Files.copy(a, b, StandardCopyOption.REPLACE_EXISTING);
        System.out.println(Files.mismatch(a, b) + " " + Files.readString(b));
        Files.createDirectory(sub);
        try { Files.move(a, b); } catch (FileAlreadyExistsException e) { System.out.println("exists"); }
        Files.move(a, sub.resolve("c.txt"));
        Files.copy(new ByteArrayInputStream(new byte[] {65, 66}), sub.resolve("d.txt"));
        try (Stream<Path> all = Files.walk(folder)) {
            System.out.println(all.map(p -> folder.relativize(p).toString()).sorted().toList());
        }
        try (InputStream in = Files.newInputStream(sub.resolve("d.txt")); OutputStream out = Files.newOutputStream(b)) {
            out.write(in.readAllBytes());
        }
        System.out.println(Files.readString(b));
        Path temporary = Files.createTempFile("x", ".y");
        System.out.println(Files.exists(temporary) + " " + temporary.getFileName().toString().endsWith(".y"));
        Files.delete(temporary);
        List<Path> all = new ArrayList<>(Files.walk(folder).toList());
        Collections.reverse(all);
        for (Path p : all) Files.delete(p);
        System.out.println(Files.exists(folder));
    }

    static void timer() throws InterruptedException {
        Timer timer = new Timer();
        List<String> done = Collections.synchronizedList(new ArrayList<>());
        TimerTask never = new TimerTask() { public void run() { done.add("never"); } };
        timer.schedule(new TimerTask() { public void run() { done.add("second"); } }, 60);
        timer.schedule(new TimerTask() { public void run() { done.add("first"); } }, 20);
        timer.schedule(never, 40);
        System.out.println(never.cancel() + " " + never.cancel());
        timer.schedule(new TimerTask() {
            int left = 3;
            public void run() {
                done.add("tick");
                if (--left == 0) cancel();
            }
        }, 100, 5);
        Thread.sleep(400);
        timer.cancel();
        System.out.println(done);
        attempt(() -> { timer.schedule(never, 5); return ""; });
        attempt(() -> { new Timer(true).schedule(never, -5); return ""; });
        Runtime r = Runtime.getRuntime();
        System.out.println(r.availableProcessors() > 0 && r.totalMemory() >= r.freeMemory() && r.maxMemory() > 1000000);
    }

    public static void main(String[] args) throws Exception {
        base64();
        uuid();
        decimalFormat();
        arrays();
        collections();
        text();
        properties();
        files();
        timer();
    }
}
