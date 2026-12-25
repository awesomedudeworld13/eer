// style: class
import java.util.Arrays;
import java.util.List;

// The rest of java.util.Arrays: text, comparison, filling and views.
public class ArraysUtility {
    public static void main(String[] args) {
        System.out.println(Arrays.toString(new int[] {1, -2, 3}));
        System.out.println(Arrays.toString(new int[0]));
        int[] missing = null;
        System.out.println(Arrays.toString(missing));
        System.out.println(Arrays.toString(new long[] {1L << 40}) + Arrays.toString(new short[] {1, 2})
            + Arrays.toString(new byte[] {(byte) 255}));
        System.out.println(Arrays.toString(new char[] {'a', ' ', '1'}) + Arrays.toString(new boolean[] {true, false}));
        System.out.println(Arrays.toString(new double[] {1, 0.1, 1e10, Double.NaN, -0.0}) + Arrays.toString(new float[] {0.1f}));
        System.out.println(Arrays.toString(new String[] {"a", "", null, "b, c"}));
        System.out.println(Arrays.toString(new Object[] {1, "x", 2.5, 'c', null, true}));

        System.out.println(Arrays.deepToString(new int[][] {{1, 2}, {}, {3}}));
        System.out.println(Arrays.deepToString(new int[][] {null, {4}}));
        System.out.println(Arrays.deepToString(new int[2][2][2]));
        System.out.println(Arrays.deepToString(new String[][] {{"a", null}, {"b"}}));
        System.out.println(Arrays.deepToString(new char[][] {{'x'}, {'y', 'z'}}));
        System.out.println(Arrays.deepToString(new String[] {"flat"}));

        int[] a = {1, 2, 3};
        int[] b = {1, 2, 3};
        System.out.println("equals " + Arrays.equals(a, b) + " " + a.equals(b) + " " + (a == b) + " " + a.equals(a));
        System.out.println("different " + Arrays.equals(a, new int[] {1, 2}) + " " + Arrays.equals(a, new int[] {1, 2, 4}) + " "
            + Arrays.equals(a, null) + " " + Arrays.equals(missing, null));
        System.out.println("strings " + Arrays.equals(new String[] {"a", null}, new String[] {"a", null}) + " "
            + Arrays.equals(new String[] {"a"}, new String[] {"A"}));
        System.out.println("doubles " + Arrays.equals(new double[] {Double.NaN}, new double[] {Double.NaN}) + " "
            + Arrays.equals(new double[] {0.0}, new double[] {-0.0}));
        int[][] x = {{1}, {2, 3}};
        int[][] y = {{1}, {2, 3}};
        System.out.println("nested " + Arrays.equals(x, y) + " " + Arrays.deepEquals(x, y));
        System.out.println("hashCode " + Arrays.hashCode(a) + " " + Arrays.hashCode(new int[0]) + " "
            + Arrays.hashCode(missing) + " " + Arrays.hashCode(new String[] {"a", "b"}) + " " + Arrays.deepHashCode(x));
        System.out.println("compare " + Arrays.compare(a, new int[] {1, 3}) + " " + Arrays.compare(a, new int[] {1, 2}) + " "
            + Arrays.compare(a, b) + ", mismatch " + Arrays.mismatch(a, new int[] {1, 2, 9}) + " " + Arrays.mismatch(a, b));

        int[] filled = new int[5];
        Arrays.fill(filled, 7);
        Arrays.fill(filled, 1, 3, 0);
        System.out.println("fill " + Arrays.toString(filled));
        char[] line = new char[6];
        Arrays.fill(line, '-');
        System.out.println(line);
        boolean[] flags = new boolean[3];
        Arrays.fill(flags, true);
        System.out.println(Arrays.toString(flags));
        String[] texts = new String[2];
        Arrays.fill(texts, "same");
        System.out.println(Arrays.toString(texts));
        int[][] grid = new int[2][3];
        for (int[] row : grid) Arrays.fill(row, -1);
        System.out.println(Arrays.deepToString(grid));
        double[] doubles = new double[2];
        Arrays.fill(doubles, 1);
        System.out.println(Arrays.toString(doubles));
        int[] squares = new int[6];
        Arrays.setAll(squares, i -> i * i);
        System.out.println("setAll " + Arrays.toString(squares));

        // asList is a view: the size is fixed, and writes reach the array.
        String[] words = {"c", "a", "b"};
        List<String> list = Arrays.asList(words);
        list.set(0, "z");
        words[1] = "y";
        System.out.println(list + " " + Arrays.toString(words) + " " + list.size());
        list.sort(null);
        System.out.println("sorted through the view " + Arrays.toString(words));
        try {
            list.add("d");
        } catch (UnsupportedOperationException e) {
            System.out.println("cannot add");
        }
        List<Integer> numbers = Arrays.asList(3, 1, 2);
        System.out.println(numbers + " " + numbers.contains(1) + " " + numbers.indexOf(2) + " " + numbers.get(0));
        System.out.println(Arrays.asList("one") + " " + Arrays.asList().size());
        Integer[] back = numbers.toArray(new Integer[0]);
        back[0]++;
        System.out.println(back[0] + " " + numbers.get(0) + " " + back.length);
    }
}
