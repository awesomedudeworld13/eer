// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

public class Main {
    static StringBuilder log = new StringBuilder();
    static int next(String s, int v) { log.append(s); return v; }
    static class Base {
        static { log.append("[Base static]"); }
        int x = next("[Base x]", 1);
        { log.append("[Base init]"); }
        Base() { log.append("[Base ctor]"); hook(); }
        void hook() { log.append("[Base hook]"); }
        static String who() { return "Base"; }
        String name = "base";
        Object self() { return this; }
    }
    static class Derived extends Base {
        static { log.append("[Derived static]"); }
        int y = next("[Derived y]", 2);
        String name = "derived";
        Derived() { this(7); log.append("[Derived ctor]"); }
        Derived(int z) { super(); log.append("[Derived(" + z + ")]"); }
        @Override void hook() { log.append("[Derived hook " + y + "]"); }
        static String who() { return "Derived"; }
        @Override Derived self() { return this; }
        String names() { return name + super.name + ((Base) this).name; }
    }
    interface Shape { double area(); default String info() { return getClass().getSimpleName() + String.format(" %.2f", area()); } static Shape unit() { return () -> 1.0; } }
    record Circle(double r) implements Shape { Circle { if (r < 0) throw new IllegalArgumentException("negative: " + r); } public double area() { return Math.PI * r * r; } }
    record Pair<A, B>(A first, B second) { static <T> Pair<T, T> twin(T t) { return new Pair<>(t, t); } <C> Pair<A, C> with(C c) { return new Pair<>(first, c); } }
    enum Op implements IntBinaryOperator {
        ADD("+") { public int applyAsInt(int a, int b) { return a + b; } },
        MUL("*") { public int applyAsInt(int a, int b) { return a * b; } };
        final String sign; Op(String sign) { this.sign = sign; }
    }
    static class Res implements AutoCloseable {
        final String n; Res(String n) { this.n = n; System.out.println("open " + n); }
        public void close() throws Exception { System.out.println("close " + n); throw new Exception("close-" + n); }
    }
    static int fin() { int i = 1; try { return i; } finally { i = 5; } }
    @SuppressWarnings("finally") static int fin2() { while (true) { try { throw new RuntimeException("lost"); } finally { break; } } return 9; }
    static String kind(Object o) {
        return switch (o) {
            case null -> "null!";
            case Integer i when i > 10 -> "big " + i;
            case Integer i -> "int " + i;
            case String s when s.isEmpty() -> "empty";
            case String s -> "str " + s.length();
            case Pair<?, ?>(Integer a, Pair<?, ?>(var b, String c)) -> "nested " + a + b + c;
            case Pair<?, ?> p -> "pair " + p;
            case int[] arr -> "ints " + arr.length;
            case Op op -> "op " + op.sign;
            default -> o.getClass().getName();
        };
    }
    static int sum(int... xs) { int s = 0; for (int x : xs) s += x; return s; }
    static String over(Object o) { return "Object"; } static String over(long l) { return "long"; } static String over(Integer i) { return "Integer"; } static String over(int... i) { return "varargs"; }
    static <T extends Comparable<? super T>> T best(Collection<? extends T> c) { Iterator<? extends T> it = c.iterator(); T b = it.next(); while (it.hasNext()) { T n = it.next(); if (n.compareTo(b) > 0) b = n; } return b; }
    class Inner { int v = count++; class Deep { int w = v + count; } }
    int count = 10;
    public static void main(String[] args) throws Exception {
        Derived d = new Derived();
        System.out.println(log);
        System.out.println(d.names() + Base.who() + Derived.who() + d.x + d.y + (d.self() == d));
        Base bb = d;
        System.out.println(bb.name + ((Derived) bb).name);
        System.out.println(new Circle(2).info() + " " + Shape.unit().area());
        try { new Circle(-1);
        } catch (IllegalArgumentException e) { System.out.println(e);
        }
        System.out.println(Pair.twin(3).with("x") + " " + new Pair<>(1, null).equals(new Pair<>(1, null)) + " " + new Pair<>("a", 2).hashCode());
        for (Op op : Op.values()) System.out.println(op + op.sign + op.applyAsInt(6, 7) + op.ordinal() + Op.valueOf("ADD").compareTo(op));
        try (Res a = new Res("a"); Res b = new Res("b")) { System.out.println("body");
        throw new IllegalStateException("body");
        } catch (Exception e) { System.out.println(e.getMessage() + Arrays.stream(e.getSuppressed()).map(Throwable::getMessage).toList());
        } finally { System.out.println("finally");
        }
        System.out.println(fin() + " " + fin2());
        for (Object o : new Object[] {null, 5, 50, "", "abc", new Pair<>(1, new Pair<>(2.5, "z")), new Pair<>(1, 2), new int[3], Op.MUL, 2.5}) System.out.println(kind(o));
        System.out.println(sum() + sum(1) + sum(1, 2, 3) + sum(new int[] {4, 5}));
        byte bt = 5;
        char ch = 'c';
        System.out.println(over(bt) + over(ch) + over(5) + over(5L) + over((Integer) 5) + over(2.0) + over() + over(1, 2) + over("s"));
        System.out.println(best(List.of(3, 9, 2)) + best(Arrays.asList("b", "zz", "a")));
        Main m = new Main();
        Main.Inner in = m.new Inner();
        Inner.Deep deep = in.new Deep();
        System.out.println(in.v + " " + deep.w + " " + m.count);
        outer: for (int i = 0; i < 5; i++) { for (int j = 0; j < 5; j++) { if (j == 3) continue outer;
        if (i == 2) break outer;
        System.out.print(i * 10 + j + " ");
        } } System.out.println();
        int k = 3;
        switch (k) { case 1: System.out.println("one");
        case 3: System.out.println("three");
        case 4: System.out.println("four");
        break;
        default: System.out.println("never");
        }
        int[] arr = {1, 2, 3, 4};
        int idx = 0;
        arr[idx++] = arr[idx] + idx++;
        System.out.println(Arrays.toString(arr) + idx);
        idx = 1;
        idx = idx++ + ++idx;
        System.out.println(idx);
        int[][] jag = new int[3][];
        jag[0] = new int[] {1};
        jag[2] = new int[2];
        System.out.println(Arrays.deepToString(jag));
        long[][][] cube = new long[2][3][4];
        cube[1][2][3] = 7;
        System.out.println(Arrays.deepToString(cube[1]));
        Integer i1 = 127, i2 = 127, i3 = 1000, i4 = 1000;
        System.out.println((i1 == i2) + " " + i3.equals(i4) + " " + (i3 <= i4));
        Object tern = true ? 1 : 2.0;
        System.out.println(tern);
        String s1 = "hello", s2 = "hel" + "lo";
        System.out.println(s1 == s2);
        System.out.println(1 + 2 + "3" + 4 + 5 + 'c' + 1.0f + null + true);
        char cc = 'a';
        cc += 1;
        cc++;
        System.out.println(cc + 1);
        System.out.println((char) (cc + 1));
        System.out.println("" + cc + 1);
        System.out.println(-7 / 2 + " " + -7 % 2 + " " + Math.floorDiv(-7, 2) + " " + Math.floorMod(-7, 2) + " " + (-7 >> 1) + " " + (-7 >>> 28) + " " + (1 << 33) + " " + (1L << 33) + " " + 5.5 % 2 + " " + -5.5 % 2 + " " + 0.0 / 0 + " " + 1 / 0.0 + " " + (int) Double.NaN + " " + (long) 1e30 + " " + (byte) 200 + " " + (int) 3.99e9f);
        Supplier<Supplier<String>> ss = () -> () -> "deep";
        System.out.println(ss.get().get());
        Function<Integer, Function<Integer, Integer>> add = a -> b -> a + b;
        System.out.println(add.apply(3).apply(4));
        BiFunction<Integer, Integer, Integer> mul = (a, b) -> a * b;
        System.out.println(mul.andThen(x -> x + 1).apply(5, 6));
        UnaryOperator<String> up = String::toUpperCase;
        System.out.println(up.andThen(String::length).apply("abc"));
        Function<String, Integer> parse = Integer::parseInt;
        System.out.println(parse.compose((Double x) -> "" + x.intValue()).apply(9.9));
        Supplier<List<String>> mk = ArrayList::new;
        List<String> made = mk.get();
        made.add("q");
        System.out.println(made);
        IntFunction<int[]> mkArr = int[]::new;
        System.out.println(mkArr.apply(4).length);
        Runnable r = new Runnable() { int c = 0;
        @Override public void run() { c++;
        System.out.println("anon " + c + true);
        } };
        r.run();
        r.run();
        int hash = 0;
        for (char c : "polynomial".toCharArray()) hash = 31 * hash + c;
        System.out.println(hash == "polynomial".hashCode());
        do { hash /= 10;
        } while (hash != 0);
        System.out.println(hash);
        label: { if (hash == 0) break label;
        System.out.println("skipped");
        } final int fz;
        if (hash == 0) fz = 1;
        else fz = 2;
        System.out.println(fz);
        var list = new ArrayList<Map<String, List<Integer>>>();
        list.add(new TreeMap<>(Map.of("k", List.of(1, 2))));
        for (var e : list.get(0).entrySet()) System.out.println(e.getKey() + e.getValue().get(1));
        assert hash == 0 : "no";
        ;
    }
}
