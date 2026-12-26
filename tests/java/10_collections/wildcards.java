// style: class
import java.util.*;
import java.util.function.*;

public class wildcards {
    record Pair<A, B>(A first, B second) {}

    static class Box<T> {
        T value;
        int uses = 0;
        Box(T value) { this.value = value; }
        T get() { uses++; return value; }
        void set(T v) { value = v; }
        <R> Box<R> map(Function<? super T, ? extends R> f) { return new Box<>(f.apply(value)); }
        boolean same(Object o) { return o instanceof Box<?> b && Objects.equals(value, b.value); }
    }

    static class NumberBox<N extends Number> extends Box<N> {
        NumberBox(N n) { super(n); }
        double twice() { return value.doubleValue() * 2; }
    }

    interface Shape { double area(); }
    record Square(double side) implements Shape { public double area() { return side * side; } }
    record Circle(double r) implements Shape { public double area() { return 3 * r * r; } }

    static double total(List<? extends Shape> shapes) {
        double sum = 0;
        for (Shape s : shapes) sum += s.area();
        return sum;
    }

    static void swap(List<?> list, int i, int j) { swapHelper(list, i, j); }
    private static <T> void swapHelper(List<T> list, int i, int j) {
        T old = list.get(i);
        list.set(i, list.get(j));
        list.set(j, old);
    }

    static List<?> pick(int n) {
        if (n == 0) return List.of(1, 2, 3);
        if (n == 1) return new ArrayList<>(List.of("a", "b"));
        return List.of(2.5, 'x', "mixed");
    }

    static String describe(Object o) {
        if (o instanceof List<?> l) return "list of " + l.size() + ": " + l;
        if (o instanceof Map<?, ?> m) {
            StringBuilder sb = new StringBuilder("map:");
            for (Map.Entry<?, ?> e : m.entrySet()) sb.append(' ').append(e.getKey()).append('>').append(e.getValue());
            return sb.toString();
        }
        if (o instanceof Pair<?, ?> p) return "pair of " + p.first() + " and " + p.second();
        if (o instanceof Box<?> b) return "box of " + b.get() + " used " + b.uses;
        return "other " + o;
    }

    static void fill(List<? super Integer> out) {
        for (int i = 0; i < 3; i++) out.add(i);
    }

    static class Registry {
        private final Map<Class<?>, List<?>> all = new LinkedHashMap<>();
        private final List<Box<?>> boxes = new ArrayList<>();
        void put(Class<?> c, List<?> l) { all.put(c, l); }
        void add(Box<?> b) { boxes.add(b); }
        void show() {
            for (Map.Entry<Class<?>, List<?>> e : all.entrySet()) {
                System.out.println(e.getKey().getSimpleName() + " " + e.getValue());
            }
            for (Box<?> b : boxes) System.out.println(b.value + " " + b.get());
        }
    }

    public static void main(String[] args) {
        for (int i = 0; i < 3; i++) {
            List<?> l = pick(i);
            Object first = l.get(0);
            System.out.println(l + " " + first + " " + l.size() + " " + l.contains("b") + " " + l.indexOf(2) + " " + l.contains(null == first));
        }
        List<Integer> numbers = new ArrayList<>(List.of(4, 5, 6));
        List<? extends Number> n = numbers;
        double sum = 0;
        for (Number x : n) sum += x.doubleValue();
        System.out.println(sum + " " + n.get(1).intValue());
        n = List.of(1.5, 2.5);
        System.out.println(n);

        List<? super Integer> sink = numbers;
        sink.add(7);
        fill(sink);
        Object top = sink.get(0);
        System.out.println(numbers + " " + top);
        List<Object> objects = new ArrayList<>();
        fill(objects);
        List<? super Integer> other = objects;
        other.add(9);
        System.out.println(objects);

        swap(numbers, 0, 2);
        List<?> hidden = numbers;
        swap(hidden, 0, 1);
        System.out.println(hidden);

        System.out.println(total(List.of(new Square(2), new Circle(1))));
        List<Circle> circles = new ArrayList<>();
        circles.add(new Circle(2));
        List<? extends Shape> shapes = circles;
        System.out.println(total(shapes) + " " + shapes.get(0));

        System.out.println(describe(List.of(1, 2)));
        System.out.println(describe(Map.of("k", 5)));
        System.out.println(describe(new Pair<>(1, "z")));
        Box<Double> box = new Box<>(2.5);
        System.out.println(describe(box) + " " + describe(box));
        System.out.println(describe(42));

        Box<?> any = new Box<>(10);
        System.out.println(any.map(v -> v + "!").get() + " " + any.value);
        any = new Box<>("text");
        System.out.println(any.map(v -> v.toString().length()).get() + " " + any.uses);
        System.out.println(new Box<>(3).same(new Box<>(3)) + " " + new Box<>(3).same(new Box<>("3")));
        NumberBox<?> nb = new NumberBox<>(4L);
        System.out.println(nb.twice() + " " + nb.get().intValue());
        Box<? extends Number> numberBox = nb;
        System.out.println(numberBox.get().intValue() + 1);

        Registry r = new Registry();
        r.put(String.class, List.of("s"));
        r.put(Integer.class, List.of(1, 2));
        r.add(box);
        r.add(any);
        r.show();

        Map<String, ?> m = new TreeMap<>(Map.of("a", 1, "b", 2));
        for (String k : m.keySet()) System.out.println(k + "=" + m.get(k));
        System.out.println(m.containsKey("a") + " " + m.containsValue("a") + " " + m.values());
        for (Map.Entry<String, ?> e : m.entrySet()) System.out.println(e);

        Supplier<?> s = () -> 5;
        System.out.println(s.get());
        Supplier<String> text = () -> "supplied";
        s = text;
        System.out.println(s.get());
        Comparable<?> c = "x";
        System.out.println(c);
        Iterator<?> it = numbers.iterator();
        int count = 0;
        while (it.hasNext()) { it.next(); count++; }
        System.out.println(count);

        Object o = numbers;
        List<?> back = (List<?>) o;
        System.out.println(back.size() + " " + back.equals(numbers) + " " + (back.hashCode() == numbers.hashCode()));
        List<Object> copy = new ArrayList<>(back);
        copy.add("end");
        System.out.println(copy);
        System.out.println(back.stream().map(x -> "<" + x + ">").toList());
        System.out.println(Arrays.toString(back.toArray()));
        back.remove(0);
        back.remove(Integer.valueOf(7));
        System.out.println(numbers);
        back.clear();
        System.out.println(numbers.isEmpty() + " " + Collections.unmodifiableList(back));
        List<List<?>> lists = new ArrayList<>();
        lists.add(List.of(1));
        lists.add(List.of("q", "r"));
        for (List<?> l : lists) for (Object x : l) System.out.print(x + " ");
        System.out.println();
        Class<?> k = "abc".getClass();
        System.out.println(k.getSimpleName() + " " + (k == String.class));
        List<?>[] table = new List<?>[2];
        table[0] = List.of(1);
        table[1] = List.of("t");
        System.out.println(table[0].get(0) + " " + table[1]);
        try {
            Object bad = List.of("s");
            Map<?, ?> wrong = (Map<?, ?>) bad;
            System.out.println(wrong);
        } catch (ClassCastException e) {
            System.out.println("not a map");
        }
    }
}
