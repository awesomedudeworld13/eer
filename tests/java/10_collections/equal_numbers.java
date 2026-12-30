// style: class
import java.util.*;
import java.util.function.*;

// Comparing boxed numbers: only the same type with the same value is equal.
public class equal_numbers {
    record Mixed(int a, long b, double c, char d, boolean e, byte f, Integer g, Double h) {}
    public static void main(String[] args) {
        Integer i = 5, big = 1000, big2 = 1000, none = null;
        Long l = 5L;
        Double d = 0.0, nan = Double.NaN;
        Character c = 'a';
        Byte b = 5;
        Object o = 5;
        System.out.println(i.equals(5) + " " + i.equals(5L) + " " + i.equals('\5') + " " + i.equals((byte) 5) + " " + i.equals(l) + " " + i.equals(none) + " " + i.equals(null) + " " + i.equals(o) + " " + big.equals(big2));
        System.out.println(l.equals(5) + " " + l.equals(5L) + " " + l.equals(i) + " " + d.equals(-0.0) + " " + d.equals(0) + " " + d.equals(0f) + " " + nan.equals(Double.NaN) + " " + c.equals(97) + " " + c.equals('a') + " " + b.equals(5) + " " + b.equals((byte) 5) + " " + Boolean.TRUE.equals(true));
        System.out.println(Objects.equals(1, 1L) + " " + Objects.equals(1, 1) + " " + Objects.equals(none, null) + " " + Objects.equals(i, none) + " " + Objects.equals(none, i) + " " + Objects.equals(0.0, -0.0) + " " + Objects.equals(o, i) + " " + Objects.equals('a', 97));
        BiPredicate<Integer, Integer> same = Integer::equals;
        BiFunction<Object, Object, Boolean> any = Objects::equals;
        System.out.println(same.test(big, big2) + " " + any.apply(3, 3) + " " + any.apply(3, 3L));
        Mixed m = new Mixed(1, 2, Double.NaN, 'x', true, (byte) 3, null, -0.0), n = new Mixed(1, 2, Double.NaN, 'x', true, (byte) 3, null, -0.0);
        System.out.println(m.equals(n) + " " + (m.hashCode() == n.hashCode()) + " " + m.equals(new Mixed(1, 2, Double.NaN, 'x', true, (byte) 3, null, 0.0)) + " " + m.equals(new Mixed(1, 2, Double.NaN, 'x', true, (byte) 3, 0, -0.0)) + " " + m.equals(null));
        List<Integer> list = Arrays.asList(4, null, 1000);
        List<Double> reals = List.of(0.0, Double.NaN);
        System.out.println(list.indexOf(big) + " " + list.indexOf(null) + " " + list.indexOf(5) + " " + reals.indexOf(-0.0) + " " + reals.indexOf(Double.NaN) + " " + list.equals(Arrays.asList(4, null, 1000)) + " " + Arrays.equals(new Integer[] {1, null}, new Integer[] {1, null}));
        try { none.equals(i); } catch (NullPointerException e) { System.out.println("null"); }
    }
}
