// style: class
import java.util.Arrays;

// clone, copyOf, copyOfRange and System.arraycopy. All of them copy one level only.
public class ArraysCopy {
    static class Box {
        int value;

        Box(int value) { this.value = value; }

        @Override
        public String toString() { return "Box" + value; }
    }

    public static void main(String[] args) {
        int[] a = {1, 2, 3, 4, 5};
        int[] b = a.clone();
        b[0] = 100;
        System.out.println(Arrays.toString(a) + " " + Arrays.toString(b) + " " + (a == b));

        int[][] grid = {{1, 2}, {3, 4}};
        int[][] shallow = grid.clone();
        shallow[0][0] = 50;
        shallow[1] = new int[] {9, 9};
        System.out.println("shallow: " + Arrays.deepToString(grid) + " " + Arrays.deepToString(shallow));
        int[][] deep = new int[grid.length][];
        for (int i = 0; i < grid.length; i++) deep[i] = grid[i].clone();
        deep[0][0] = -1;
        System.out.println("deep: " + Arrays.deepToString(grid) + " " + Arrays.deepToString(deep));

        Box[] boxes = {new Box(1), new Box(2)};
        Box[] copy = boxes.clone();
        copy[0].value = 7;
        copy[1] = new Box(8);
        System.out.println(Arrays.toString(boxes) + " " + Arrays.toString(copy));

        System.out.println("copyOf shorter " + Arrays.toString(Arrays.copyOf(a, 3)));
        System.out.println("copyOf longer " + Arrays.toString(Arrays.copyOf(a, 7)));
        System.out.println("copyOf empty " + Arrays.toString(Arrays.copyOf(a, 0)));
        System.out.println("copyOf strings " + Arrays.toString(Arrays.copyOf(new String[] {"x"}, 3)));
        System.out.println("copyOf booleans " + Arrays.toString(Arrays.copyOf(new boolean[] {true}, 2)));
        System.out.println("copyOf doubles " + Arrays.toString(Arrays.copyOf(new double[] {1.5}, 2)));
        System.out.println("copyOf chars " + Arrays.copyOf(new char[] {'a', 'b'}, 3).length);

        System.out.println("copyOfRange inside " + Arrays.toString(Arrays.copyOfRange(a, 1, 4)));
        System.out.println("copyOfRange past the end " + Arrays.toString(Arrays.copyOfRange(a, 3, 8)));
        System.out.println("copyOfRange from the end " + Arrays.toString(Arrays.copyOfRange(a, 5, 6)));
        System.out.println("copyOfRange empty " + Arrays.toString(Arrays.copyOfRange(a, 2, 2)));
        System.out.println("copyOfRange chars " + new String(Arrays.copyOfRange("substring".toCharArray(), 3, 9)));

        int[] target = new int[8];
        System.arraycopy(a, 1, target, 3, 4);
        System.out.println("arraycopy " + Arrays.toString(target));
        System.arraycopy(a, 0, target, 0, 0);
        System.arraycopy(a, 5, target, 8, 0);
        System.out.println("nothing copied " + Arrays.toString(target));

        // The ranges may overlap, in both directions.
        int[] c = {1, 2, 3, 4, 5, 6};
        System.arraycopy(c, 0, c, 2, 4);
        System.out.println("to the right " + Arrays.toString(c));
        c = new int[] {1, 2, 3, 4, 5, 6};
        System.arraycopy(c, 2, c, 0, 4);
        System.out.println("to the left " + Arrays.toString(c));
        String[] words = {"a", "b", "c", "d"};
        System.arraycopy(words, 0, words, 1, 3);
        System.out.println("strings " + Arrays.toString(words));
        long[] longs = {1L << 40, 2, 3};
        System.arraycopy(longs, 0, longs, 1, 2);
        System.out.println("longs " + Arrays.toString(longs));

        // An array list by hand: insert and remove by moving the rest.
        int[] items = new int[2];
        int size = 0;
        for (int i = 0; i < 9; i++) {
            if (size == items.length) items = Arrays.copyOf(items, items.length * 2);
            int at = i % 2 == 0 ? 0 : size;
            System.arraycopy(items, at, items, at + 1, size - at);
            items[at] = i;
            size++;
        }
        System.out.println(size + " of " + items.length + ": " + Arrays.toString(Arrays.copyOf(items, size)));
        for (int at : new int[] {0, 3, size - 3}) {
            System.arraycopy(items, at + 1, items, at, size - at - 1);
            size--;
        }
        System.out.println("removed: " + Arrays.toString(Arrays.copyOf(items, size)));

        int[] joined = Arrays.copyOf(a, a.length + b.length);
        System.arraycopy(b, 0, joined, a.length, b.length);
        System.out.println("joined " + Arrays.toString(joined));
        int[] empty = new int[0].clone();
        System.out.println("empty " + empty.length + " " + Arrays.equals(a, a.clone()));
    }
}
