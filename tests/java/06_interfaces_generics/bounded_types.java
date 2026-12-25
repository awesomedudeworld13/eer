// style: class
import java.util.ArrayList;
import java.util.List;

// Type parameters with bounds: inside the class the methods of the bound may be called.
public class BoundedTypes {
    static <T extends Comparable<T>> T max(List<T> list) {
        T best = list.get(0);
        for (T t : list) if (t.compareTo(best) > 0) best = t;
        return best;
    }

    static <T extends Comparable<T>> T max(T a, T b) { return a.compareTo(b) >= 0 ? a : b; }

    static <T extends Comparable<T>> T clamp(T x, T low, T high) {
        return x.compareTo(low) < 0 ? low : x.compareTo(high) > 0 ? high : x;
    }

    static <T extends Comparable<T>> void sort(T[] a) {
        for (int i = 1; i < a.length; i++) {
            T x = a[i];
            int j = i;
            while (j > 0 && a[j - 1].compareTo(x) > 0) {
                a[j] = a[j - 1];
                j--;
            }
            a[j] = x;
        }
    }

    static <T extends Comparable<T>> boolean isSorted(List<T> list) {
        for (int i = 1; i < list.size(); i++) if (list.get(i - 1).compareTo(list.get(i)) > 0) return false;
        return true;
    }

    static <N extends Number> double sum(List<N> numbers) {
        double sum = 0;
        for (N n : numbers) sum += n.doubleValue();
        return sum;
    }

    interface Shape {
        double area();
        default String unit() { return "cm2"; }
    }

    static class Square implements Shape, Comparable<Square> {
        final double side;

        Square(double side) { this.side = side; }

        public double area() { return side * side; }
        public int compareTo(Square other) { return Double.compare(side, other.side); }

        @Override
        public String toString() { return "Square" + side; }
    }

    static class BigSquare extends Square {
        BigSquare(double side) { super(side * 10); }

        @Override
        public String unit() { return "big " + super.unit(); }
    }

    // Two bounds: a shape that can also be compared.
    static <T extends Shape & Comparable<T>> String largest(List<T> shapes) {
        T best = max(shapes);
        return best + " with " + best.area() + " " + best.unit();
    }

    static class SortedBag<T extends Comparable<T>> {
        private final List<T> items = new ArrayList<>();

        void add(T item) {
            int at = items.size();
            while (at > 0 && items.get(at - 1).compareTo(item) > 0) at--;
            items.add(at, item);
        }

        T smallest() { return items.isEmpty() ? null : items.get(0); }

        T median() { return items.get(items.size() / 2); }

        int below(T limit) {
            int n = 0;
            for (T t : items) if (t.compareTo(limit) < 0) n++;
            return n;
        }

        @Override
        public String toString() { return items.toString(); }
    }

    static class Cage<S extends Shape> {
        private final S shape;

        Cage(S shape) { this.shape = shape; }

        S open() { return shape; }

        double bars() { return shape.area() * 4; }
    }

    static class Version implements Comparable<Version> {
        final int major;
        final int minor;

        Version(int major, int minor) {
            this.major = major;
            this.minor = minor;
        }

        @Override
        public int compareTo(Version o) { return major != o.major ? major - o.major : minor - o.minor; }

        @Override
        public String toString() { return major + "." + minor; }
    }

    public static void main(String[] args) {
        System.out.println(max(List.of(3, 9, 2)) + " " + max(List.of("fig", "pear", "apple")) + " " + max(List.of(1.5, -2.0))
            + " " + max(List.of('q', 'b')));
        System.out.println(max(3, 7) + " " + max("a", "b") + " " + max(new Version(1, 9), new Version(1, 10)));
        System.out.println(clamp(5, 1, 3) + " " + clamp(-5, 1, 3) + " " + clamp(2, 1, 3) + " " + clamp("m", "a", "f") + " "
            + clamp(0.5, 0.0, 1.0));

        Integer[] numbers = {5, 2, 8, 1};
        String[] words = {"pear", "fig", "apple"};
        Version[] versions = {new Version(2, 0), new Version(1, 5), new Version(1, 2)};
        sort(numbers);
        sort(words);
        sort(versions);
        System.out.println(List.of(numbers) + " " + List.of(words) + " " + List.of(versions));
        System.out.println(isSorted(List.of(1, 2, 2, 3)) + " " + isSorted(List.of("b", "a")) + " "
            + isSorted(new ArrayList<Integer>()));

        System.out.println(sum(List.of(1, 2, 3)) + " " + sum(List.of(0.5, 0.25)) + " " + sum(new ArrayList<Long>()));
        List<Number> mixed = new ArrayList<>();
        mixed.add(1);
        mixed.add(2.5);
        mixed.add(10L);
        System.out.println(sum(mixed) + " " + mixed);

        List<Square> squares = new ArrayList<>(List.of(new Square(2), new BigSquare(1), new Square(3)));
        System.out.println(largest(squares));

        SortedBag<Integer> bag = new SortedBag<>();
        System.out.println(bag.smallest() + " " + bag);
        for (int x : new int[] {5, 3, 9, 3, 7}) bag.add(x);
        System.out.println(bag + " " + bag.smallest() + " " + bag.median() + " " + bag.below(7));
        SortedBag<String> texts = new SortedBag<>();
        for (String w : "the quick brown fox".split(" ")) texts.add(w);
        System.out.println(texts + " " + texts.median().toUpperCase());

        Cage<BigSquare> cage = new Cage<>(new BigSquare(2));
        System.out.println(cage.bars() + " " + cage.open().side + " " + cage.open().unit());
    }
}
