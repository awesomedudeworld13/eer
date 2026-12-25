// style: class
import java.util.Arrays;

// A method with `...` takes any number of arguments, or one array.
public class Varargs {
    static int sum(int... numbers) {
        int total = 0;
        for (int n : numbers) total += n;
        return total;
    }

    static String join(String separator, String... parts) {
        String result = "";
        for (int i = 0; i < parts.length; i++) result += (i > 0 ? separator : "") + parts[i];
        return result;
    }

    static String describe(Object... values) {
        if (values == null) return "no array";
        String result = values.length + ":";
        for (Object v : values) result += " " + v;
        return result;
    }

    static double average(double first, double... rest) {
        double total = first;
        for (double r : rest) total += r;
        return total / (rest.length + 1);
    }

    static void clear(int... a) {
        Arrays.fill(a, 0);
    }

    // Methods without `...` win, even when they need a conversion.
    static String pick(int a, int b) { return "two ints"; }
    static String pick(long a, long b) { return "two longs"; }
    static String pick(Integer a, Integer b) { return "two boxed"; }
    static String pick(int... a) { return "varargs " + a.length; }

    static String only(Object o) { return "object " + o; }
    static String only(int... a) { return "ints " + a.length; }

    static String kind(char... c) { return "chars " + c.length; }
    static String kind(int... c) { return "ints " + c.length; }
    static String kind(double... c) { return "doubles " + c.length; }

    static int count(int[]... rows) {
        int total = 0;
        for (int[] row : rows) total += row.length;
        return total;
    }

    static <T> String all(T... items) {
        return items.length + " " + Arrays.toString(items);
    }

    static <T extends Comparable<T>> T largest(T first, T... others) {
        T best = first;
        for (T o : others) if (o.compareTo(best) > 0) best = o;
        return best;
    }

    final String text;

    Varargs(String... words) { text = join("-", words); }

    public static void main(String... args) {
        System.out.println(sum() + " " + sum(5) + " " + sum(1, 2, 3) + " " + sum(new int[] {4, 5}) + " " + sum(new int[0]));
        System.out.println(sum('a', (byte) 1, (short) 2));
        System.out.println("[" + join(",") + "] [" + join(",", "a") + "] [" + join(",", "a", "b", "c") + "]");
        System.out.println(join("/", new String[] {"x", "y"}) + " " + join("+", "p", null));

        System.out.println(describe());
        System.out.println(describe(1, "two", 3.0, '4', null, true, 5L));
        System.out.println(describe(new Object[] {"a", "b"}));
        System.out.println(describe((Object) null));
        System.out.println(describe((Object[]) null));
        System.out.println(describe(new int[] {1, 2, 3}).startsWith("1:"));
        System.out.println(describe(new Object[] {"a"}, "b").startsWith("2:"));

        System.out.println(average(4) + " " + average(1, 2) + " " + average(1, 2, 6));
        int[] a = {1, 2, 3};
        clear(a);
        int x = 5;
        clear(x, x);
        System.out.println(Arrays.toString(a) + " " + x);

        byte b = 1;
        System.out.println(pick(1, 2) + ", " + pick(1L, 2) + ", " + pick(b, 'c') + ", " + pick(1) + ", " + pick(1, 2, 3)
            + ", " + pick());
        System.out.println(pick(Integer.valueOf(1), Integer.valueOf(2)));
        System.out.println(only(1) + ", " + only(1, 2) + ", " + only() + ", " + only("text"));
        System.out.println(kind('a', 'b') + ", " + kind(1) + ", " + kind('a', 1) + ", " + kind(1.5f, 2));
        System.out.println(count() + " " + count(a) + " " + count(a, new int[] {1}, a) + " " + count(new int[][] {{1}, {2, 3}}));
        System.out.println(all("a", "b") + " " + all(1, 2, 3) + " " + all());
        System.out.println(largest(3) + " " + largest(3, 9, 4) + " " + largest("pear", "plum", "fig"));
        System.out.println(new Varargs("one", "two").text + "|" + new Varargs().text + "|");
        System.out.println(String.format("%s-%s-%s", "a", 2, 3.0) + " " + Math.max(sum(1, 2), sum(3)));
    }
}
