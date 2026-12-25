// Flips the front of every permutation of n cards until card 0 is on top: small int arrays and
// unpredictable loops.

/** Goes through all permutations of the numbers 0 to n - 1. */
class Permutations {
    final int[] current;
    private final int[] turnsLeft;

    Permutations(int n) {
        current = new int[n];
        turnsLeft = new int[n];
        for (int i = 0; i < n; i++) {
            current[i] = i;
            turnsLeft[i] = i + 1;
        }
    }

    /** Moves to the next permutation. Returns false when all have been seen. */
    boolean next() {
        // Rotate the first two numbers. When that brings them back to where they started, rotate
        // the first three, and so on.
        for (int last = 1; last < current.length; last++) {
            int first = current[0];
            for (int i = 0; i < last; i++) {
                current[i] = current[i + 1];
            }
            current[last] = first;
            turnsLeft[last]--;
            if (turnsLeft[last] > 0) {
                return true;
            }
            turnsLeft[last] = last + 1;
        }
        return false;
    }
}

class Main {
    /** How many flips it takes to bring card 0 to the top. The top card says how many to flip. */
    static int countFlips(int[] deck) {
        int flips = 0;
        int top = deck[0];
        while (top != 0) {
            for (int low = 0, high = top; low < high; low++, high--) {
                int temp = deck[low];
                deck[low] = deck[high];
                deck[high] = temp;
            }
            flips++;
            top = deck[0];
        }
        return flips;
    }

    public static void main(String[] args) {
        int n = args.length > 0 ? Integer.parseInt(args[0]) : 11;
        Permutations permutations = new Permutations(n);
        int[] deck = new int[n];
        int most = 0;
        int checksum = 0;
        int sign = 1;
        do {
            for (int i = 0; i < n; i++) {
                deck[i] = permutations.current[i];
            }
            int flips = countFlips(deck);
            most = Math.max(most, flips);
            checksum += sign * flips;
            sign = -sign;
        } while (permutations.next());
        System.out.println("checksum: " + checksum);
        System.out.println("most flips: " + most);
    }
}
