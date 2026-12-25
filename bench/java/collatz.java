// Finds the longest Collatz chain: long arithmetic in an unpredictable loop.

class Main {
    /** How many steps it takes to get from n to 1. */
    static int chainLength(long n) {
        int steps = 0;
        while (n != 1) {
            if (n % 2 == 0) {
                n = n / 2;
            } else {
                n = 3 * n + 1;
            }
            steps++;
        }
        return steps;
    }

    public static void main(String[] args) {
        int limit = args.length > 0 ? Integer.parseInt(args[0]) : 3_000_000;
        int longest = 0;
        int start = 0;
        long total = 0;
        for (int i = 1; i <= limit; i++) {
            int steps = chainLength(i);
            total += steps;
            if (steps > longest) {
                longest = steps;
                start = i;
            }
        }
        System.out.println("longest chain: " + longest + " steps from " + start);
        System.out.println("total steps: " + total);
    }
}
