// HashMap<Integer, Integer>: inserts, lookups, updates and removals with random keys.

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
    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 1_000_000;
        int range = 2 * n;
        Lcg random = new Lcg(1);
        Map<Integer, Integer> map = new HashMap<>();

        for (int i = 0; i < n; i++) {
            map.put(random.next(range), i);
        }
        System.out.println("inserted: " + map.size());

        int found = 0;
        long sum = 0;
        for (int i = 0; i < 2 * n; i++) {
            Integer value = map.get(random.next(range));
            if (value != null) {
                found++;
                sum += value;
            }
        }
        System.out.println("found: " + found + ", sum: " + sum);

        for (int i = 0; i < n; i++) {
            int key = random.next(range);
            map.put(key, map.getOrDefault(key, 0) + 1);
        }
        System.out.println("after updates: " + map.size());

        int removed = 0;
        for (int i = 0; i < n; i++) {
            if (map.remove(random.next(range)) != null) {
                removed++;
            }
        }
        System.out.println("removed: " + removed);

        long keys = 0;
        long values = 0;
        for (Map.Entry<Integer, Integer> entry : map.entrySet()) {
            keys += entry.getKey();
            values += entry.getValue();
        }
        System.out.println("left: " + map.size() + ", keys: " + keys + ", values: " + values);
    }
}
