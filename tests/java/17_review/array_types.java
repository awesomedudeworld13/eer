// style: class
import java.util.*;
class Main {
    interface Shape { } static class Circle implements Shape { public String toString() { return "circle"; } } static class Big extends Circle {} static class Square implements Shape { public String toString() { return "square"; } }
    static void put(Object[] a, Object v) { try { a[0] = v; System.out.println("ok " + a[0]); } catch (ArrayStoreException e) { System.out.println("no " + e.getMessage()); } }
    static <T> void fill(T[] a, T v) { a[0] = v; }
    static void copy(Object a, Object b) { try { System.arraycopy(a, 0, b, 0, 2); System.out.println(Arrays.toString((Object[]) b)); } catch (ArrayStoreException e) { System.out.println("no " + Arrays.toString((Object[]) b)); } }
    enum Level { LOW { int v() { return 1; } }, HIGH { int v() { return 2; } }; abstract int v(); }
    enum Say implements Runnable { A { public void run() { System.out.println("a!"); } }, B { public void run() { System.out.println("b!"); } } }
    public static void main(String[] args) {
        put(new Object[1], 5); put(new String[1], 5); put(new String[1], "s"); put(new String[1], null); put(new Circle[1], new Square()); put(new Circle[1], new Big()); put(new Shape[1], new Square()); put(new Shape[1], "x");
        Shape[] s = new Circle[2]; try { s[1] = new Square(); } catch (ArrayStoreException e) { System.out.println("no"); } s[1] = new Circle(); System.out.println(Arrays.toString(s));
        copy(new Object[] {"a", "b"}, new String[2]); copy(new Object[] {"a", 5}, new String[2]); copy(new Circle[] {new Big(), new Circle()}, new Shape[2]); copy(new Shape[] {new Big(), new Square()}, new Circle[2]);
        Object[] objs = {"x", "y"}; String[] strs = new String[2]; System.arraycopy(objs, 0, strs, 0, 2); System.out.println(strs[1].length());
        fill(new Object[1], "x"); fill(strs, "z"); System.out.println(strs[0]); Object o = strs; ((Object[]) o)[1] = "w"; System.out.println(strs[1]);
        for (Say x : Say.values()) x.run(); for (Level l : Level.values()) System.out.print(l.v()); System.out.println();
        Object[] list = List.of("p", "q").toArray(); System.out.println(list.length); String[] typed = List.of("p", "q").toArray(new String[0]); System.out.println(typed[1]); Object[] copy = Arrays.copyOf(typed, 3); copy[2] = "r"; System.out.println(Arrays.toString(copy));
    }
}
