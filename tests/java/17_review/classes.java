// style: class
import java.util.*;
import java.util.function.*;

public class Main {
    static abstract class Shape<T extends Shape<T>> { String label = "?"; abstract T me(); T named(String s) { label = s; return me(); } } static class Sq extends Shape<Sq> { int side; Sq me() { return this; } Sq side(int s) { side = s; return this; } public String toString() { return label + side; } }
    interface A { default String hi() { return "A"; } } interface B extends A { default String hi() { return "B" + A.super.hi(); } } interface C extends A { default String hi() { return "C"; } } static class D implements B, C { public String hi() { return B.super.hi() + C.super.hi(); } }
    static class P { private int secret = 1; int get() { return secret; } static P make() { return new P(); } protected void f(Object o) { System.out.println("P.f(Object)"); } void f(String s) { System.out.println("P.f(String)"); } } static class Q extends P { private int secret = 2; int both() { return secret + super.get(); } @Override protected void f(Object o) { System.out.println("Q.f(Object)"); super.f(o); } void f(Integer i) { System.out.println("Q.f(Integer)"); } }
    static class Stack2<E> { private E[] items; private int n; @SuppressWarnings("unchecked") Stack2() { items = (E[]) new Object[2]; } void push(E e) { if (n == items.length) items = Arrays.copyOf(items, n * 2); items[n++] = e; } E pop() { if (n == 0) throw new RuntimeException("empty"); E e = items[--n]; items[n] = null; return e; } boolean isEmpty() { return n == 0; } }
    static class Matrix { final double[][] d; Matrix(double[][] d) { this.d = d; } Matrix times(Matrix o) { int n = d.length, m = o.d[0].length; double[][] r = new double[n][m]; for (int i = 0; i < n; i++) for (int j = 0; j < m; j++) for (int k = 0; k < o.d.length; k++) r[i][j] += d[i][k] * o.d[k][j]; return new Matrix(r); } }
    static class Event implements Comparable<Event> { final long time; final String what; Event(long t, String w) { time = t; what = w; } @Override public int compareTo(Event e) { int c = Long.compare(time, e.time); return c != 0 ? c : what.compareTo(e.what); } }
    static class Graph { final Map<String, Map<String, Integer>> adj = new TreeMap<>(); void edge(String a, String b, int w) { adj.computeIfAbsent(a, k -> new TreeMap<>()).put(b, w); adj.computeIfAbsent(b, k -> new TreeMap<>()).put(a, w); } Map<String, Integer> dijkstra(String s) { Map<String, Integer> dist = new TreeMap<>(); PriorityQueue<Map.Entry<String, Integer>> q = new PriorityQueue<>(Map.Entry.comparingByValue()); q.add(Map.entry(s, 0)); while (!q.isEmpty()) { var e = q.poll(); if (dist.putIfAbsent(e.getKey(), e.getValue()) != null) continue; for (var n : adj.get(e.getKey()).entrySet()) if (!dist.containsKey(n.getKey())) q.add(new AbstractMap.SimpleEntry<>(n.getKey(), e.getValue() + n.getValue())); } return dist; } }
    enum Planet { MERCURY(3.303e+23, 2.4397e6), EARTH(5.976e+24, 6.37814e6); private final double mass, radius; private static final Map<String, Planet> BY = new HashMap<>(); static { for (Planet p : values()) BY.put(p.name().toLowerCase(), p); } Planet(double m, double r) { mass = m; radius = r; } double g() { return 6.67300E-11 * mass / (radius * radius); } static Planet of(String s) { return BY.get(s); } }
    static int calls; static boolean side(boolean b) { calls++; return b; } static int depth(int n) { return n == 0 ? 0 : 1 + depth(n - 1); } static int f(int x) { System.out.print("f" + x + " "); return x; }
    static String cls(Object o) { if (!(o instanceof Number n)) return "not"; return n.intValue() + n.getClass().getSimpleName(); } static long gcd(long a, long b) { return b == 0 ? a : gcd(b, a % b); } static <K, V extends Comparable<V>> K argmax(Map<K, V> m) { K best = null; V bv = null; for (Map.Entry<K, V> e : m.entrySet()) if (bv == null || e.getValue().compareTo(bv) > 0) { best = e.getKey(); bv = e.getValue(); } return best; }
    static double avg(Collection<? extends Number> c) { double s = 0; for (Number n : c) s += n.doubleValue(); return c.isEmpty() ? 0 : s / c.size(); } static void addAll(List<? super Integer> l) { for (int i = 0; i < 3; i++) l.add(i); } @FunctionalInterface interface Tri<X, Y, Z, R> { R apply(X x, Y y, Z z); default <S> Tri<X, Y, Z, S> then(Function<? super R, ? extends S> g) { return (x, y, z) -> g.apply(apply(x, y, z)); } }
    static int x = 10; int y = x * 2; static final int[] SQ = new int[5]; static { for (int i = 0; i < SQ.length; i++) SQ[i] = i * i; } { y += 1; } static class Singleton { private static Singleton one; static int made; private Singleton() { made++; } static synchronized Singleton get() { if (one == null) one = new Singleton(); return one; } }
    public static void main(String[] args) throws Exception {
        System.out.println(new Sq().named("s").side(3));
        System.out.println(new D().hi());
        P q = new Q();
        q.f("s");
        q.f((Object) "s");
        q.f(5);
        ((Q) q).f(5);
        System.out.println(((Q) q).both() + q.get());
        Stack2<String> st = new Stack2<>();
        for (String s : "a b c d e".split(" ")) st.push(s);
        while (!st.isEmpty()) System.out.print(st.pop());
        System.out.println();
        System.out.println(Arrays.deepToString(new Matrix(new double[][] {{1, 2}, {3, 4}}).times(new Matrix(new double[][] {{0, 1}, {1, 0}})).d));
        TreeSet<Event> ev = new TreeSet<>();
        ev.add(new Event(5, "b"));
        ev.add(new Event(5, "a"));
        ev.add(new Event(1, "z"));
        ev.add(new Event(5, "a"));
        for (Event e : ev) System.out.print(e.time + e.what + " ");
        System.out.println(ev.size() + ev.first().what + ev.higher(new Event(1, "z")).what);
        Graph g = new Graph();
        g.edge("a", "b", 7);
        g.edge("a", "c", 3);
        g.edge("c", "b", 1);
        g.edge("b", "d", 2);
        g.edge("c", "d", 8);
        System.out.println(g.dijkstra("a"));
        for (Planet p : Planet.values()) System.out.printf("%s %.2f%n", p, p.g());
        System.out.println(Planet.of("earth") + " " + Planet.of("pluto") + " " + Planet.valueOf("EARTH").getDeclaringClass().getSimpleName());
        if (side(false) && side(true) | side(true)) { } if (side(true) || side(false)) { } if (side(false) & side(true)) { } System.out.println(calls + " " + depth(5000));
        int r = f(1) + f(2) * f(3) - (f(4) + f(5));
        System.out.println(r);
        int[] a = new int[3];
        int i = 0;
        a[i] = i = 2;
        System.out.println(Arrays.toString(a) + i);
        a[f(0)] += f(7);
        System.out.println(a[0]);
        i = 5;
        i += i++ + ++i;
        System.out.println(i);
        i = i-- - --i;
        System.out.println(i);
        System.out.println(cls(5) + cls(2.7) + cls("s") + cls(3L) + cls(null));
        System.out.println(gcd(1071, 462) + " " + argmax(Map.of("a", 1, "b", 5, "c", 3)) + " " + avg(List.of(1, 2, 4)) + avg(new ArrayList<Double>()));
        List<Number> nums = new ArrayList<>(List.of(1.5));
        addAll(nums);
        System.out.println(nums);
        Tri<Integer, Integer, Integer, Integer> tri = (x, y, z) -> x * y + z;
        System.out.println(tri.then(v -> "r" + v).apply(2, 3, 4));
        System.out.println(new Main().y + SQ[3] + x);
        Singleton.get();
        Singleton.get();
        System.out.println(Singleton.made);
        Object[] objs = {1, "two", 3.0, 'c', 4L, null, new int[] {1}, List.of(), Planet.EARTH, (Runnable) () -> {}};
        int cnt = 0;
        for (Object o : objs) { if (o instanceof String || o instanceof Integer) cnt++;
        if (o instanceof Comparable<?>) cnt += 10;
        if (o instanceof Runnable) cnt += 100;
        } System.out.println(cnt);
        int[][] tri2 = new int[5][];
        for (int n = 0; n < 5; n++) { tri2[n] = new int[n + 1];
        tri2[n][0] = tri2[n][n] = 1;
        for (int k = 1; k < n; k++) tri2[n][k] = tri2[n - 1][k - 1] + tri2[n - 1][k];
        } System.out.println(Arrays.toString(tri2[4]));
        Iterator<Integer> it = new Iterator<>() { int c = 0;
        public boolean hasNext() { return c < 3;
        } public Integer next() { return c++;
        } };
        Iterable<Integer> itb = () -> it;
        for (int v : itb) System.out.print(v);
        System.out.println();
        class Local { int v;
        Local(int v) { this.v = v;
        } int plus() { return v + cnt();
        } int cnt() { return x;
        } } System.out.println(new Local(5).plus());
        BiFunction<Integer, Integer, Integer>[] ops = new BiFunction[2];
        ops[0] = (p, s) -> p + s;
        ops[1] = Math::max;
        System.out.println(ops[0].apply(2, 3) + ops[1].apply(2, 3));
        Comparator<String> cmp = Comparator.comparing(String::length);
        cmp = cmp.reversed().thenComparing(Comparator.naturalOrder());
        List<String> ws = new ArrayList<>(List.of("bb", "a", "ccc", "aa", "c"));
        ws.sort(cmp);
        System.out.println(ws);
        ws.sort(null);
        System.out.println(ws);
        ws.replaceAll(s -> s + s.length());
        System.out.println(ws);
        Thread th = new Thread(() -> System.out.println("in thread"));
        th.start();
        th.join();
        StringBuilder s1 = new StringBuilder("x"), s2 = s1;
        s2.append("y");
        System.out.println(s1 == s2 ? s1 : "no");
        final int[] counter = {0};
        Runnable inc = () -> counter[0]++;
        inc.run();
        inc.run();
        System.out.println(counter[0]);
        long big = Integer.MAX_VALUE;
        big++;
        int ov = Integer.MAX_VALUE;
        ov++;
        short sh = (short) 40000;
        sh += 1;
        byte by = (byte) (127 + 1);
        System.out.println(big + " " + ov + " " + sh + " " + by + " " + (5 & 6 | 1 ^ 3) + " " + (~5) + " " + (char) 98 + (int) 'b' + (5 > 3 == true) + 010 + 0b101 + 1_000 + 0xFFL + 1e2 + .5f);
        char c = 'a';
        c += 2;
        c++;
        switch (c) { case 'd' -> System.out.println("d!");
        default -> System.out.println("?");
        } String res = switch (3) { case 1, 2 -> "low";
        case 3 -> { String z = "three";
        yield z + "!";
        } default -> "high";
        };
        System.out.println(res);
        String sw = "b";
        switch (sw) { case "a": case "b": System.out.print("ab ");
        case "c": System.out.println("c");
        break;
        default: System.out.println("d");
        } StringBuilder tt = new StringBuilder();
        try { try { throw new IllegalArgumentException("in");
        } finally { tt.append("f1 ");
        } } catch (IllegalArgumentException e) { tt.append(e.getMessage());
        try { throw new RuntimeException("again", e);
        } catch (RuntimeException e2) { tt.append(e2.getCause() == e);
        } } finally { tt.append(" f2");
        } System.out.println(tt);
    }
}
