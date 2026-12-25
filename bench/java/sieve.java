// The sieve of Eratosthenes: strided writes to a boolean array.

class Main {
    static final int ROUNDS = 20;

    /** How many primes there are up to the limit. */
    static int countPrimes(int limit) {
        boolean[] composite = new boolean[limit + 1];
        for (int i = 2; i * i <= limit; i++) {
            if (!composite[i]) {
                for (int j = i * i; j <= limit; j += i) {
                    composite[j] = true;
                }
            }
        }

        int count = 0;
        for (int i = 2; i <= limit; i++) {
            if (!composite[i]) {
                count++;
            }
        }
        return count;
    }

    public static void main(String[] args) {
        int limit = args.length > 0 ? Integer.parseInt(args[0]) : 10_000_000;
        long total = 0;
        for (int round = 0; round < ROUNDS; round++) {
            total += countPrimes(limit - round);
        }
        System.out.println("primes: " + total);
    }
}
