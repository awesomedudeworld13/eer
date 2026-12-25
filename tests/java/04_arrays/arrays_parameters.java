// style: top-level
import java.util.Arrays;

// A method receives a copy of the reference, not of the array.

void doubleAll(int[] a) {
    for (int i = 0; i < a.length; i++) a[i] *= 2;
}

void replace(int[] a) {
    a = new int[] {0, 0, 0};
    a[0] = 99;
}

void increase(int x) {
    x++;
}

void swap(int[] a, int i, int j) {
    int t = a[i];
    a[i] = a[j];
    a[j] = t;
}

int[] minAndMax(int[] a) {
    int[] result = {a[0], a[0]};
    for (int x : a) {
        result[0] = Math.min(result[0], x);
        result[1] = Math.max(result[1], x);
    }
    return result;
}

int[] merge(int[] a, int[] b) {
    int[] result = new int[a.length + b.length];
    int i = 0;
    int j = 0;
    for (int k = 0; k < result.length; k++) {
        if (j == b.length || i < a.length && a[i] <= b[j]) result[k] = a[i++];
        else result[k] = b[j++];
    }
    return result;
}

int[] without(int[] a, int unwanted) {
    int kept = 0;
    for (int x : a) if (x != unwanted) kept++;
    int[] result = new int[kept];
    int at = 0;
    for (int x : a) if (x != unwanted) result[at++] = x;
    return result;
}

boolean contains(String[] words, String wanted) {
    for (String w : words) if (w.equals(wanted)) return true;
    return false;
}

void fillRow(int[][] grid, int row, int value) {
    for (int c = 0; c < grid[row].length; c++) grid[row][c] = value;
}

void replaceRow(int[][] grid, int row) {
    grid[row] = new int[] {row};
}

double average(double[] values) {
    if (values.length == 0) return 0;
    double sum = 0;
    for (double v : values) sum += v;
    return sum / values.length;
}

long maxSubarray(int[] a) {
    long best = a[0];
    long current = 0;
    for (int x : a) {
        current = Math.max(current + x, x);
        best = Math.max(best, current);
    }
    return best;
}

int[] self(int[] a) {
    return a;
}

int[] shared = {1, 2, 3};

int[] expose() {
    return shared;
}

int[] protect() {
    return shared.clone();
}

void main() {
    int[] a = {1, 2, 3};
    doubleAll(a);
    System.out.println("doubled " + Arrays.toString(a));
    replace(a);
    System.out.println("not replaced " + Arrays.toString(a));
    increase(a[0]);
    System.out.println("element passed by value " + a[0]);
    swap(a, 0, 2);
    System.out.println("swapped " + Arrays.toString(a));
    swap(a, 1, 1);
    System.out.println("with itself " + Arrays.toString(a));

    int[] limits = minAndMax(new int[] {4, -2, 9, 3});
    System.out.println("min " + limits[0] + ", max " + limits[1]);
    System.out.println("merged " + Arrays.toString(merge(new int[] {1, 4, 6, 9}, new int[] {2, 3, 7})));
    System.out.println("merged with empty " + Arrays.toString(merge(new int[0], new int[] {5})));
    System.out.println("without 2 " + Arrays.toString(without(new int[] {2, 1, 2, 3, 2}, 2)));
    System.out.println(contains(new String[] {"a", "b"}, "b") + " " + contains(new String[] {}, "b"));

    int[][] grid = new int[3][3];
    fillRow(grid, 1, 5);
    fillRow(grid, 2, grid[1][0] + 1);
    replaceRow(grid, 0);
    System.out.println(Arrays.deepToString(grid));

    System.out.println("average " + average(new double[] {1, 2, 4}) + " " + average(new double[0]));
    System.out.println("best subarray " + maxSubarray(new int[] {-2, 1, -3, 4, -1, 2, 1, -5, 4}) + " "
        + maxSubarray(new int[] {-5, -3}));

    System.out.println("same array " + (self(a) == a) + " " + (self(a) == a.clone()));
    self(a)[1] = 1000;
    System.out.println("written through the result " + a[1]);
    expose()[0] = 100;
    protect()[1] = 200;
    System.out.println("shared " + Arrays.toString(shared));

    int[] b = {1, 2, 3, 4, 5};
    int[] c = b;
    b = Arrays.copyOf(b, 3);
    b[0] = 7;
    System.out.println(Arrays.toString(b) + " " + Arrays.toString(c));
    int left = 10;
    int right = 20;
    int[] pair = {left, right};
    swap(pair, 0, 1);
    System.out.println(left + " " + right + " " + pair[0] + " " + pair[1]);
    char[] word = "stressed".toCharArray();
    for (int i = 0, j = word.length - 1; i < j; i++, j--) {
        char t = word[i];
        word[i] = word[j];
        word[j] = t;
    }
    System.out.println(new String(word));
}
