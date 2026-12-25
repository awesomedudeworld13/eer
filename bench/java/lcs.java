// Longest common subsequence of string pairs: charAt and a 2-D int table.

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
    static String randomText(Lcg random, int length) {
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < length; i++) {
            text.append((char) ('a' + random.next(4)));
        }
        return text.toString();
    }

    static String longestCommon(String a, String b) {
        int[][] best = new int[a.length() + 1][b.length() + 1];
        for (int i = 1; i <= a.length(); i++) {
            for (int j = 1; j <= b.length(); j++) {
                if (a.charAt(i - 1) == b.charAt(j - 1)) {
                    best[i][j] = best[i - 1][j - 1] + 1;
                } else {
                    best[i][j] = Math.max(best[i - 1][j], best[i][j - 1]);
                }
            }
        }

        // Walk back through the table to collect the letters.
        StringBuilder common = new StringBuilder();
        int i = a.length();
        int j = b.length();
        while (i > 0 && j > 0) {
            if (a.charAt(i - 1) == b.charAt(j - 1)) {
                common.append(a.charAt(i - 1));
                i--;
                j--;
            } else if (best[i - 1][j] >= best[i][j - 1]) {
                i--;
            } else {
                j--;
            }
        }
        return common.reverse().toString();
    }

    public static void main(String[] args) {
        int length = args.length > 0 ? Integer.parseInt(args[0]) : 2000;
        Lcg random = new Lcg(1);
        String text = randomText(random, length);
        int total = 0;
        long checksum = 0;
        for (int round = 0; round < 100; round++) {
            String common = longestCommon(text, randomText(random, length));
            total += common.length();
            for (int i = 0; i < common.length(); i++) {
                checksum = (checksum * 31 + common.charAt(i)) % 1_000_000_007;
            }
        }
        System.out.println("letters in common: " + total);
        System.out.println("checksum: " + checksum);
    }
}
