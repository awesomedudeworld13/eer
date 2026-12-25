// Dynamic programming over one-dimensional tables: a knapsack, and counting with prefix sums.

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
    static final int MODULUS = 1_000_000_007;

    /** best[total] is the highest value that fits into that weight. Offers one more item to pack. */
    static void addItem(int[] best, int weight, int value) {
        for (int total = best.length - 1; total >= weight; total--) {
            best[total] = Math.max(best[total], best[total - weight] + value);
        }
    }

    /** ways[total] is how many ways there are to pick that many things. Adds a kind that has limit of them. */
    static void addKind(long[] ways, long[] prefix, int limit) {
        for (int total = 0; total < ways.length; total++) {
            prefix[total + 1] = (prefix[total] + ways[total]) % MODULUS;
        }
        for (int total = 0; total < ways.length; total++) {
            int first = Math.max(0, total - limit);
            ways[total] = (prefix[total + 1] - prefix[first] + MODULUS) % MODULUS;
        }
    }

    public static void main(String[] args) {
        int size = args.length > 0 ? Integer.parseInt(args[0]) : 150_000;
        Lcg random = new Lcg(1);
        int[] best = new int[size + 1];
        long[] ways = new long[size + 1];
        long[] prefix = new long[size + 2];
        ways[0] = 1;
        for (int i = 0; i < 1000; i++) {
            int weight = 1 + random.next(1000);
            int value = 1 + random.next(1000);
            addItem(best, weight, value);
            addKind(ways, prefix, 1 + random.next(1000));
        }
        System.out.println("knapsack: " + best[size]);
        System.out.println("ways: " + ways[size]);
    }
}
