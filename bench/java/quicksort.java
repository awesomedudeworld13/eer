// A hand-written quicksort on random ints: array access and unpredictable branches.

/** Random numbers that are the same in every language. */
class Lcg {
    private long state;

    Lcg(long seed) {
        state = seed;
    }

    /** A number from 0 to bound - 1. */
    int next(int bound) {
        state = state * 6364136223846793005L + 1442695040888963407L;
        return (int) (state >>> 33) % bound;
    }
}

class Main {
    static void quicksort(int[] a, int low, int high) {
        int pivot = a[(low + high) >>> 1];
        int i = low;
        int j = high;
        while (i <= j) {
            while (a[i] < pivot) {
                i++;
            }
            while (a[j] > pivot) {
                j--;
            }
            if (i <= j) {
                int temp = a[i];
                a[i] = a[j];
                a[j] = temp;
                i++;
                j--;
            }
        }
        if (low < j) {
            quicksort(a, low, j);
        }
        if (i < high) {
            quicksort(a, i, high);
        }
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 10_000_000;
        int[] a = new int[n];
        Lcg random = new Lcg(1);
        for (int i = 0; i < n; i++) {
            a[i] = random.next(1_000_000_000);
        }

        quicksort(a, 0, n - 1);

        int misplaced = 0;
        for (int i = 1; i < n; i++) {
            if (a[i - 1] > a[i]) {
                misplaced++;
            }
        }
        long checksum = 0;
        for (int i = 0; i < n; i += 100) {
            checksum = (checksum * 31 + a[i]) % 1_000_000_007;
        }
        System.out.println("misplaced: " + misplaced);
        System.out.println("smallest: " + a[0] + ", middle: " + a[n / 2] + ", largest: " + a[n - 1]);
        System.out.println("checksum: " + checksum);
    }
}
