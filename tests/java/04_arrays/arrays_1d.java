// style: class
// Declaring, filling and reading arrays of one dimension.
public class Arrays1d {
    static int[] field;
    static final int[] SHARED = {1, 2, 3};

    static String show(int[] a) {
        String s = "[";
        for (int i = 0; i < a.length; i++) s += (i > 0 ? " " : "") + a[i];
        return s + "]";
    }

    static int[] reversed(int[] a) {
        int[] result = new int[a.length];
        for (int i = 0; i < a.length; i++) result[a.length - 1 - i] = a[i];
        return result;
    }

    public static void main(String[] args) {
        // Every element starts as zero, false or null.
        int[] ints = new int[3];
        long[] longs = new long[1];
        short[] shorts = new short[1];
        byte[] bytes = new byte[1];
        char[] chars = new char[1];
        float[] floats = new float[1];
        double[] doubles = new double[1];
        boolean[] booleans = new boolean[1];
        String[] strings = new String[2];
        System.out.println(show(ints) + " " + longs[0] + " " + shorts[0] + " " + bytes[0] + " " + (int) chars[0] + " "
            + floats[0] + " " + doubles[0] + " " + booleans[0] + " " + strings[0]);
        System.out.println("field " + (field == null) + ", empty length " + new int[0].length);

        int[] a = {5, 3, 8, 1};
        int b[] = new int[] {4, 4, 4,};
        int[] c = {}, d = {7};
        int[] e, f[];
        e = new int[] {1};
        f = new int[][] {{1, 2}, {3}};
        System.out.println(show(a) + show(b) + show(c) + show(d) + show(e) + show(f[0]) + show(f[1]));
        System.out.println("lengths " + a.length + b.length + c.length + d.length + e.length + f.length);

        a[0] = 10;
        a[a.length - 1] = a[0] + a[1];
        a[1]++;
        a[2] *= 2;
        System.out.println(show(a));
        int i = 1;
        a[i++] = i;
        a[i] = a[i - 1] + a[i + 1];
        System.out.println(show(a) + " i " + i);

        // Two variables, one array.
        int[] same = a;
        same[0] = -1;
        System.out.println(a[0] + " " + (a == same) + " " + (a == reversed(reversed(a))));
        same = new int[] {9};
        System.out.println(a.length + " " + same.length);
        SHARED[1] = 20;
        System.out.println("final array " + show(SHARED));
        field = SHARED;
        field[2] = 30;
        System.out.println("through the field " + SHARED[2]);

        int[] data = {12, -7, 45, 0, 33, -7, 18};
        int sum = 0;
        int min = data[0];
        int max = data[0];
        int maxAt = 0;
        for (int k = 0; k < data.length; k++) {
            sum += data[k];
            if (data[k] < min) min = data[k];
            if (data[k] > max) {
                max = data[k];
                maxAt = k;
            }
        }
        System.out.println("sum " + sum + ", min " + min + ", max " + max + " at " + maxAt + ", average " + sum / data.length
            + " or " + (double) sum / data.length);
        System.out.println("reversed " + show(reversed(data)));
        for (int l = 0, r = data.length - 1; l < r; l++, r--) {
            int t = data[l];
            data[l] = data[r];
            data[r] = t;
        }
        System.out.println("in place " + show(data));
        int first = data[0];
        for (int k = 0; k < data.length - 1; k++) data[k] = data[k + 1];
        data[data.length - 1] = first;
        System.out.println("rotated " + show(data));

        // Values are narrowed to the element type.
        byte[] small = {1, 2, (byte) 200};
        small[0] += 127;
        small[1]--;
        System.out.println("bytes " + small[0] + " " + small[1] + " " + small[2]);
        char[] word = {'a', 98, 'c'};
        word[2] += 1;
        System.out.println(word);
        long[] wide = {1, 'a', (byte) 3, 1L << 40};
        double[] fractions = {1, 2.5f, 'a', 10L};
        System.out.println(wide[0] + wide[1] + wide[2] + wide[3] + " "
            + (fractions[0] + fractions[1] + fractions[2] + fractions[3]));
        float[] single = {0.1f, 1, 3};
        single[1] /= single[2];
        System.out.println(single[0] + " " + single[1]);
        boolean[] seen = new boolean[5];
        seen[2] = true;
        seen[3] = !seen[4];
        seen[2] &= seen[1];
        System.out.println(seen[0] + " " + seen[2] + " " + seen[3]);
        String[] names = {"x", null, "z"};
        names[1] = names[0] + names[2];
        names[0] += "!";
        System.out.println(names[0] + " " + names[1] + " " + names.length);

        int[] counts = new int[10];
        for (int n = 31415926; n > 0; n /= 10) counts[n % 10]++;
        System.out.println("digits " + show(counts));
        int[] fibonacci = new int[15];
        fibonacci[0] = fibonacci[1] = 1;
        for (int k = 2; k < fibonacci.length; k++) fibonacci[k] = fibonacci[k - 1] + fibonacci[k - 2];
        System.out.println(show(fibonacci));
        System.out.println("indexed " + new int[] {10, 20, 30}[1] + " " + "xyz".toCharArray()[2] + " " + reversed(fibonacci)[0]);
        Object o = new int[] {1, 2};
        System.out.println((o instanceof int[]) + " " + (o instanceof long[]) + " " + ((int[]) o).length);
    }
}
