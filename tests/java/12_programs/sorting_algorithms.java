// style: class
import java.util.Arrays;
import java.util.Comparator;

public class SortingAlgorithms {
    interface Sorter {
        void sort(int[] a);
    }

    static long comparisons;
    static long moves;

    static boolean less(int a, int b) {
        comparisons++;
        return a < b;
    }

    static void swap(int[] a, int i, int j) {
        int t = a[i];
        a[i] = a[j];
        a[j] = t;
        moves++;
    }

    static void bubble(int[] a) {
        boolean swapped = true;
        for (int end = a.length - 1; swapped && end > 0; end--) {
            swapped = false;
            for (int i = 0; i < end; i++) {
                if (less(a[i + 1], a[i])) {
                    swap(a, i, i + 1);
                    swapped = true;
                }
            }
        }
    }

    static void selection(int[] a) {
        for (int i = 0; i < a.length - 1; i++) {
            int smallest = i;
            for (int j = i + 1; j < a.length; j++) if (less(a[j], a[smallest])) smallest = j;
            if (smallest != i) swap(a, i, smallest);
        }
    }

    static void insertion(int[] a) {
        for (int i = 1; i < a.length; i++) {
            int x = a[i];
            int j = i;
            while (j > 0 && less(x, a[j - 1])) {
                a[j] = a[--j];
                moves++;
            }
            a[j] = x;
        }
    }

    static void shell(int[] a) {
        int gap = 1;
        while (gap < a.length / 3) gap = 3 * gap + 1;
        for (; gap > 0; gap /= 3) {
            for (int i = gap; i < a.length; i++) {
                for (int j = i; j >= gap && less(a[j], a[j - gap]); j -= gap) swap(a, j, j - gap);
            }
        }
    }

    static void merge(int[] a) { mergeSort(a, new int[a.length], 0, a.length); }

    private static void mergeSort(int[] a, int[] spare, int from, int to) {
        if (to - from < 2) return;
        int middle = (from + to) >>> 1;
        mergeSort(a, spare, from, middle);
        mergeSort(a, spare, middle, to);
        int left = from;
        int right = middle;
        for (int i = from; i < to; i++) {
            if (left < middle && (right >= to || !less(a[right], a[left]))) spare[i] = a[left++];
            else spare[i] = a[right++];
            moves++;
        }
        System.arraycopy(spare, from, a, from, to - from);
    }

    static void quick(int[] a) { quickSort(a, 0, a.length - 1); }

    private static void quickSort(int[] a, int low, int high) {
        while (low < high) {
            int pivot = a[(low + high) >>> 1];
            int i = low;
            int j = high;
            while (i <= j) {
                while (less(a[i], pivot)) i++;
                while (less(pivot, a[j])) j--;
                if (i <= j) swap(a, i++, j--);
            }
            // The smaller part by recursion, the larger one in this loop
            if (j - low < high - i) {
                quickSort(a, low, j);
                low = i;
            } else {
                quickSort(a, i, high);
                high = j;
            }
        }
    }

    static void heap(int[] a) {
        for (int i = a.length / 2 - 1; i >= 0; i--) sink(a, i, a.length);
        for (int end = a.length - 1; end > 0; end--) {
            swap(a, 0, end);
            sink(a, 0, end);
        }
    }

    private static void sink(int[] a, int i, int size) {
        for (int child; (child = 2 * i + 1) < size; i = child) {
            if (child + 1 < size && less(a[child], a[child + 1])) child++;
            if (!less(a[i], a[child])) return;
            swap(a, i, child);
        }
    }

    static void counting(int[] a) {
        if (a.length == 0) return;
        int min = a[0];
        int max = a[0];
        for (int x : a) {
            min = Math.min(min, x);
            max = Math.max(max, x);
        }
        if ((long) max - min > 100_000) throw new IllegalArgumentException("range " + ((long) max - min));
        int[] counts = new int[max - min + 1];
        for (int x : a) counts[x - min]++;
        int at = 0;
        for (int i = 0; i < counts.length; i++) while (counts[i]-- > 0) a[at++] = i + min;
    }

    static void radix(int[] a) {
        int[] from = a.clone();
        for (int shift = 0; shift < 32; shift += 8) {
            int[] starts = new int[257];
            for (int x : from) starts[((x ^ 0x80000000) >>> shift & 0xff) + 1]++;
            for (int i = 0; i < 256; i++) starts[i + 1] += starts[i];
            int[] to = new int[a.length];
            for (int x : from) to[starts[(x ^ 0x80000000) >>> shift & 0xff]++] = x;
            from = to;
        }
        System.arraycopy(from, 0, a, 0, a.length);
    }

    // The same merge sort for any type and order. It keeps equal elements in their order.
    static <T> void mergeSort(T[] a, Comparator<T> order) {
        if (a.length < 2) return;
        T[] left = Arrays.copyOfRange(a, 0, a.length / 2);
        T[] right = Arrays.copyOfRange(a, a.length / 2, a.length);
        mergeSort(left, order);
        mergeSort(right, order);
        for (int i = 0, l = 0, r = 0; i < a.length; i++) {
            boolean takeLeft = r == right.length || l < left.length && order.compare(left[l], right[r]) <= 0;
            a[i] = takeLeft ? left[l++] : right[r++];
        }
    }

    public static void main(String[] args) {
        String[] names = {"bubble", "selection", "insertion", "shell", "merge", "quick", "heap", "counting", "radix"};
        Sorter[] sorters = {SortingAlgorithms::bubble, SortingAlgorithms::selection, SortingAlgorithms::insertion,
            SortingAlgorithms::shell, SortingAlgorithms::merge, SortingAlgorithms::quick, SortingAlgorithms::heap,
            SortingAlgorithms::counting, SortingAlgorithms::radix};
        int[] mixed = new int[300];
        long seed = 42;
        for (int i = 0; i < mixed.length; i++) {
            seed = (seed * 25214903917L + 11) & ((1L << 48) - 1);
            mixed[i] = (int) (seed >>> 17) % 1000;
        }
        int[][] inputs = {{}, {7}, {2, 1}, {5, 3, 8, 1, 9, 2, 7}, {3, 3, 3, 3}, {1, 2, 3, 4, 5, 6}, {6, 5, 4, 3, 2, 1},
            {-5, 10, 0, Integer.MIN_VALUE, Integer.MAX_VALUE, -1}, mixed};

        for (int s = 0; s < sorters.length; s++) {
            StringBuilder line = new StringBuilder(String.format("%-10s", names[s]));
            for (int[] input : inputs) {
                int[] a = input.clone();
                int[] expected = input.clone();
                Arrays.sort(expected);
                comparisons = 0;
                moves = 0;
                try {
                    sorters[s].sort(a);
                    line.append(Arrays.equals(a, expected) ? " ok" : " WRONG").append(comparisons).append('/').append(moves);
                } catch (IllegalArgumentException e) {
                    line.append(" (").append(e.getMessage()).append(')');
                }
            }
            System.out.println(line);
        }
        int[] shown = inputs[3].clone();
        quick(shown);
        System.out.println(Arrays.toString(shown) + " " + Arrays.toString(inputs[3]));

        String[] words = "the quick brown fox jumps over the lazy dog again".split(" ");
        mergeSort(words, Comparator.comparing(String::length));
        System.out.println(String.join(" ", words));
        mergeSort(words, Comparator.reverseOrder());
        System.out.println(String.join(" ", words));
    }
}
