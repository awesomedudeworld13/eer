// Builds words with StringBuilder and counts them in a HashMap<String, Integer>.

import java.util.HashMap;
import java.util.Map;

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
    static final String[] SYLLABLES = {
        "ba", "chi", "do", "fen", "ga", "hu", "jo", "ki", "lam", "mo",
        "ne", "or", "pi", "qua", "ru", "ste", "tu", "vi", "wo", "zan",
    };

    /** A word of one to four syllables. */
    static String randomWord(Lcg random) {
        StringBuilder word = new StringBuilder();
        int syllables = 1 + random.next(4);
        for (int i = 0; i < syllables; i++) {
            word.append(SYLLABLES[random.next(SYLLABLES.length)]);
        }
        return word.toString();
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 5_000_000;
        Lcg random = new Lcg(1);
        Map<String, Integer> counts = new HashMap<>();
        for (int i = 0; i < n; i++) {
            counts.merge(randomWord(random), 1, Integer::sum);
        }

        int total = 0;
        int most = 0;
        int once = 0;
        long letters = 0;
        for (Map.Entry<String, Integer> entry : counts.entrySet()) {
            int count = entry.getValue();
            total += count;
            most = Math.max(most, count);
            if (count == 1) {
                once++;
            }
            letters += (long) entry.getKey().length() * count;
        }
        System.out.println("words: " + total + ", different: " + counts.size());
        System.out.println("most frequent: " + most + ", seen once: " + once);
        System.out.println("letters: " + letters);
        System.out.println("moki: " + counts.getOrDefault("moki", 0));
    }
}
