// style: top-level
import java.util.*;

record Player(String name, int score) { }

String names(Player[] players) {
    StringBuilder sb = new StringBuilder();
    for (Player p : players) sb.append(p.name()).append(p.score()).append(' ');
    return sb.toString().trim();
}

void main() {
    int[] ints = {5, -3, 9, 0, 5, 2147483647, -2147483648, 1};
    Arrays.sort(ints);
    System.out.println(Arrays.toString(ints));
    int[] part = {9, 8, 7, 6, 5, 4, 3};
    Arrays.sort(part, 2, 5);
    System.out.println("range " + Arrays.toString(part));
    Arrays.sort(new int[0]);
    int[] one = {1};
    Arrays.sort(one);
    System.out.println("one " + Arrays.toString(one));

    // Negative zero comes before zero, and NaN after everything.
    double[] doubles = {0.0, Double.NaN, -1.5, -0.0, Double.POSITIVE_INFINITY, 3, Double.NEGATIVE_INFINITY, 0.0, -0.0};
    Arrays.sort(doubles);
    System.out.println(Arrays.toString(doubles));
    float[] floats = {2.5f, -2.5f, 0f};
    Arrays.sort(floats);
    System.out.println(Arrays.toString(floats));
    char[] chars = "sorting letters".toCharArray();
    Arrays.sort(chars);
    System.out.println("[" + new String(chars) + "]");
    long[] longs = {1L << 40, -1L, 1L << 33};
    Arrays.sort(longs);
    System.out.println(Arrays.toString(longs));
    byte[] bytes = {(byte) 200, 100, -1};
    Arrays.sort(bytes);
    System.out.println(Arrays.toString(bytes));

    String[] words = {"pear", "Apple", "fig", "banana", "apple", "10", "9"};
    Arrays.sort(words);
    System.out.println(Arrays.toString(words));
    Arrays.sort(words, (x, y) -> x.length() - y.length());
    System.out.println("by length " + Arrays.toString(words));
    Arrays.sort(words, Collections.reverseOrder());
    System.out.println("reversed " + Arrays.toString(words));
    Arrays.sort(words, 1, 4);
    System.out.println("middle " + Arrays.toString(words));

    Integer[] boxed = {3, 1, 2, 10};
    Arrays.sort(boxed, Comparator.reverseOrder());
    System.out.println(Arrays.toString(boxed));
    Arrays.sort(boxed, (x, y) -> x % 3 - y % 3);
    System.out.println("by remainder " + Arrays.toString(boxed));

    // Sorting objects is stable: equal ones keep their order.
    Player[] players = {
        new Player("a", 3), new Player("b", 1), new Player("c", 3), new Player("d", 2), new Player("e", 1), new Player("f", 3)
    };
    Arrays.sort(players, (x, y) -> Integer.compare(x.score(), y.score()));
    System.out.println(names(players));
    Arrays.sort(players, (x, y) -> Integer.compare(y.score(), x.score()));
    System.out.println(names(players));
    Player[] many = new Player[200];
    for (int i = 0; i < many.length; i++) many[i] = new Player("p" + i, i * 7919 % 13);
    Arrays.sort(many, (x, y) -> x.score() - y.score());
    boolean stable = true;
    for (int i = 1; i < many.length; i++) {
        int before = Integer.parseInt(many[i - 1].name().substring(1));
        int after = Integer.parseInt(many[i].name().substring(1));
        if (many[i - 1].score() == many[i].score() && before > after) stable = false;
        if (many[i - 1].score() > many[i].score()) stable = false;
    }
    System.out.println("stable " + stable + ", first " + many[0].name() + ", last " + many[199].name());
    int[][] pairs = {{3, 1}, {1, 2}, {3, 0}, {1, 1}};
    Arrays.sort(pairs, (x, y) -> x[0] != y[0] ? x[0] - y[0] : y[1] - x[1]);
    System.out.println(Arrays.deepToString(pairs));

    // A missing value gives -(place where it belongs) - 1.
    int[] sorted = {10, 20, 30, 40, 50};
    for (int wanted : new int[] {10, 30, 50, 5, 25, 45, 55}) {
        System.out.print(wanted + ":" + Arrays.binarySearch(sorted, wanted) + " ");
    }
    System.out.println();
    System.out.println("empty " + Arrays.binarySearch(new int[0], 1) + ", range " + Arrays.binarySearch(sorted, 1, 3, 40)
        + " " + Arrays.binarySearch(sorted, 1, 3, 30));
    String[] fruits = {"apple", "banana", "cherry"};
    System.out.println("strings " + Arrays.binarySearch(fruits, "banana") + " " + Arrays.binarySearch(fruits, "blueberry")
        + " " + Arrays.binarySearch(fruits, "zebra"));
    System.out.println("chars " + Arrays.binarySearch(new char[] {'a', 'c', 'e'}, 'c') + " "
        + Arrays.binarySearch(new char[] {'a', 'c', 'e'}, 'd') + ", doubles "
        + Arrays.binarySearch(new double[] {-1, 0.5, 2}, 0.5));
    Integer[] down = {9, 6, 3};
    System.out.println("with comparator " + Arrays.binarySearch(down, 6, Collections.reverseOrder()) + " "
        + Arrays.binarySearch(down, 5, Collections.reverseOrder()));

    int[] large = new int[5000];
    long seed = 42;
    for (int i = 0; i < large.length; i++) {
        seed = (seed * 1103515245L + 12345) % 2147483648L;
        large[i] = (int) (seed % 100000) - 50000;
    }
    long before = 0;
    for (int x : large) before += x;
    Arrays.sort(large);
    long after = 0;
    boolean ordered = true;
    for (int i = 0; i < large.length; i++) {
        after += large[i];
        if (i > 0 && large[i - 1] > large[i]) ordered = false;
    }
    System.out.println("large " + ordered + " " + (before == after) + " " + large[0] + " " + large[2500] + " " + large[4999]);
}
