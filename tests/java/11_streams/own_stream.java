// style: class
// A class with its own stream(), which must not be passed over.
import java.util.*;
import java.util.stream.*;

public class own_stream {
    static class Mine extends ArrayList<Integer> {
        @Override public Stream<Integer> stream() { return Stream.of(7, 8); }
    }
    static void show(List<Integer> a) { System.out.println(a.stream().map(x -> x + 1).toList()); }

    public static void main(String[] args) {
        List<Integer> a = new Mine();
        a.add(1);
        System.out.println(a.stream().map(x -> x + 1).toList());
        show(new ArrayList<Integer>() {
            @Override public Stream<Integer> stream() { return Stream.of(7, 8); }
        });
        class Inner extends ArrayList<Integer> {
            @Override public Stream<Integer> stream() { return Stream.of(9); }
        }
        show(new Inner());
        System.out.println(DoubleStream.iterate(1, v -> v / 1.01).limit(5000).parallel().map(v -> Math.sqrt(v)).sum() > 201);
        System.out.println(Stream.of(1, 2).map(x -> { if (x > 1) return "big"; return "small"; }).toList());
    }
}
