// style: top-level
// uses: wildcard
import java.util.*;

class Box<T> {
    private T value;
    private int changes = 0;

    Box(T value) { this.value = value; }

    T get() { return value; }

    void set(T value) {
        this.value = value;
        changes++;
    }

    boolean isEmpty() { return value == null; }

    int changes() { return changes; }

    @Override
    public String toString() { return "Box(" + value + ")"; }
}

class Pair<A, B> {
    final A first;
    final B second;

    Pair(A first, B second) {
        this.first = first;
        this.second = second;
    }

    Pair<B, A> swapped() { return new Pair<>(second, first); }

    <C> Pair<A, C> withSecond(C other) { return new Pair<>(first, other); }

    @Override
    public boolean equals(Object o) {
        return o instanceof Pair<?, ?> p && Objects.equals(first, p.first) && Objects.equals(second, p.second);
    }

    @Override
    public int hashCode() { return Objects.hash(first, second); }

    @Override
    public String toString() { return "<" + first + ", " + second + ">"; }
}

class Triple<A, B, C> extends Pair<A, B> {
    final C third;

    Triple(A a, B b, C c) {
        super(a, b);
        third = c;
    }

    @Override
    public String toString() { return super.toString() + "+" + third; }
}

class NumberBox extends Box<Integer> {
    NumberBox(int n) { super(n); }

    void add(int n) { set(get() + n); }
}

class Counter<K> {
    private final Map<K, Integer> counts = new HashMap<>();
    private K last;

    Counter<K> add(K key) {
        counts.put(key, counts.getOrDefault(key, 0) + 1);
        last = key;
        return this;
    }

    int count(K key) { return counts.containsKey(key) ? counts.get(key) : 0; }

    K last() { return last; }

    int kinds() { return counts.size(); }
}

class Grid<T> {
    private final List<List<T>> rows = new ArrayList<>();

    Grid(int height, int width, T start) {
        for (int r = 0; r < height; r++) {
            List<T> row = new ArrayList<>();
            for (int c = 0; c < width; c++) row.add(start);
            rows.add(row);
        }
    }

    void set(int r, int c, T value) { rows.get(r).set(c, value); }

    T get(int r, int c) { return rows.get(r).get(c); }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        for (List<T> row : rows) sb.append(row).append(' ');
        return sb.toString().trim();
    }
}

class Tree<T> {
    final T value;
    final List<Tree<T>> children = new ArrayList<>();

    Tree(T value) { this.value = value; }

    Tree<T> add(Tree<T> child) {
        children.add(child);
        return this;
    }

    int size() {
        int n = 1;
        for (Tree<T> c : children) n += c.size();
        return n;
    }

    void collect(List<T> out) {
        out.add(value);
        for (Tree<T> c : children) c.collect(out);
    }
}

void main() {
    Box<Integer> number = new Box<>(5);
    Box<String> text = new Box<>("five");
    number.set(number.get() + 1);
    text.set(text.get() + "!");
    int unboxed = number.get();
    String s = text.get();
    System.out.println(number + " " + text + " " + (unboxed + s.length()));
    Box<Box<String>> nested = new Box<>(text);
    nested.get().set("inside");
    System.out.println(nested + " " + text.get().length() + " " + text.changes());
    Box<Double> fraction = new Box<>(2.5);
    Box<Character> letter = new Box<>('x');
    Box<Boolean> flag = new Box<>(false);
    Box<int[]> array = new Box<>(new int[] {1, 2, 3});
    System.out.println(fraction.get() * 2 + " " + (char) (letter.get() + 1) + " " + !flag.get() + " " + array.get()[2]);
    Box<String> empty = new Box<>(null);
    System.out.println(empty + " " + empty.isEmpty());
    NumberBox adder = new NumberBox(10);
    adder.add(5);
    adder.add(-1);
    Box<Integer> asBox = adder;
    System.out.println(asBox.get() + " after " + asBox.changes());

    Pair<String, Integer> age = new Pair<>("Ann", 30);
    Pair<Integer, String> swapped = age.swapped();
    System.out.println(age + " " + swapped + " " + age.withSecond(1.5) + " " + (age.second + 1) + " " + age.first.length());
    System.out.println(age.equals(new Pair<>("Ann", 30)) + " " + age.equals(swapped) + " " + age.equals(swapped.swapped()) + " "
        + (age.hashCode() == swapped.swapped().hashCode()));
    Triple<Integer, Character, Long> triple = new Triple<>(1, 'b', 3L);
    System.out.println(triple + " " + triple.swapped() + " " + (triple.first + triple.third));
    List<Pair<String, Integer>> pairs = new ArrayList<>();
    for (String w : "b a c".split(" ")) pairs.add(new Pair<>(w, pairs.size()));
    System.out.println(pairs + " " + pairs.contains(new Pair<>("a", 1)) + " " + pairs.get(2).first);

    Counter<String> words = new Counter<>();
    for (String w : "to be or not to be".split(" ")) words.add(w);
    System.out.println(words.count("to") + " " + words.count("or") + " " + words.count("that") + " " + words.kinds() + " "
        + words.last());
    Counter<Integer> digits = new Counter<Integer>().add(1).add(2).add(1);
    System.out.println(digits.count(1) + " " + digits.kinds());

    Grid<Character> board = new Grid<>(2, 3, '.');
    board.set(1, 2, '#');
    Grid<Pair<Integer, Integer>> positions = new Grid<>(1, 2, new Pair<>(0, 0));
    positions.set(0, 1, new Pair<>(1, 1));
    System.out.println(board + " " + board.get(1, 2) + " " + positions);

    Tree<String> tree = new Tree<>("root").add(new Tree<>("a").add(new Tree<>("a1"))).add(new Tree<>("b"));
    List<String> all = new ArrayList<>();
    tree.collect(all);
    System.out.println(tree.size() + " " + all);
}
