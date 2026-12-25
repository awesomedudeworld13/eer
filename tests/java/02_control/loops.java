// style: class
// while, for, for-each and endless loops, with the corner cases of each.
public class Loops {
    static int calls = 0;

    static int limit() {
        calls++;
        return 3;
    }

    static int[] numbers() {
        calls++;
        return new int[] {5, 6, 7};
    }

    static int firstDivisor(int n) {
        for (int i = 2; ; i++) {
            if (n % i == 0) return i;
        }
    }

    static int find(int[][] grid, int wanted) {
        for (int r = 0; r < grid.length; r++) {
            for (int c = 0; c < grid[r].length; c++) {
                if (grid[r][c] == wanted) return r * 10 + c;
            }
        }
        return -1;
    }

    public static void main(String[] args) {
        int n = 3;
        while (n > 0) {
            System.out.print(n + " ");
            n--;
        }
        System.out.println("while, n = " + n);

        while (n > 0) System.out.println("never");
        for (int i = 5; i < 5; i++) System.out.println("never");

        for (int i = 0; i < 10; i += 3) System.out.print(i + " ");
        System.out.println("up by 3");
        for (int i = 10; i >= 0; i -= 4) System.out.print(i + " ");
        System.out.println("down by 4");
        for (int i = 1; i < 1000; i *= 3) System.out.print(i + " ");
        System.out.println("times 3");
        for (int i = 0, j = 5; i < j; i++, j--) System.out.print(i + ":" + j + " ");
        System.out.println("two variables");

        int k = 0;
        for (; k < 3; ) k++;
        System.out.println("only a condition, k = " + k);
        for (k = 10; k > 7; k--) { }
        System.out.println("variable from outside, k = " + k);
        for (int i = 0; i < 4; k += i, i++);
        System.out.println("no body, k = " + k);
        for (;;) {
            if (++k > 20) break;
        }
        System.out.println("endless with break, k = " + k);
        while (true) {
            k -= 5;
            if (k < 0) break;
        }
        System.out.println("while true, k = " + k);

        int c = 5;
        while (c --> 0) System.out.print(c + " ");
        System.out.println("c = " + c);
        c = 0;
        while (++c < 4) System.out.print(c + " ");
        System.out.println("c = " + c);

        for (int i = 0; i < 8; i++) {
            if (i % 2 == 0) continue;
            if (i == 7) break;
            System.out.print(i + " ");
        }
        System.out.println("continue still counts up");
        int w = 0;
        while (w < 8) {
            w++;
            if (w % 3 != 0) continue;
            System.out.print(w + " ");
        }
        System.out.println("continue in while");

        // The loop condition runs again before every round.
        for (int i = 0; i < limit(); i++) { }
        System.out.println("condition ran " + calls + " times");
        calls = 0;
        for (int x : numbers()) System.out.print(x + " ");
        System.out.println("array made " + calls + " time");

        // Assigning to the loop variable leaves the array alone.
        int[] a = {1, 2, 3, 4};
        for (int x : a) {
            x *= 10;
            System.out.print(x + " ");
        }
        System.out.println("array still starts with " + a[0]);
        // The array is fetched once, so a new one does not disturb the loop. New elements do show.
        for (int x : a) {
            System.out.print(x + " ");
            a[3] = 40;
            a = new int[] {9, 9, 9, 9};
        }
        System.out.println("then a[0] = " + a[0]);

        for (char letter = 'a'; letter <= 'e'; letter++) System.out.print(letter);
        System.out.println();
        int rounds = 0;
        for (byte b = 0; b >= 0; b++) rounds++;
        System.out.println("byte loop ran " + rounds + " times");
        for (long big = 1L << 33; big > 1L << 30; big /= 2) System.out.print(big + " ");
        System.out.println();
        for (double d = 0; d < 1; d += 0.25) System.out.print(d + " ");
        System.out.println();
        for (String s = "x"; s.length() < 5; s += s.length()) System.out.print(s + " ");
        System.out.println();
        for (String word : "one two three".split(" ")) System.out.print(word.length() + " ");
        System.out.println();
        for (String word : new String[0]) System.out.println("never " + word);

        // Each loop has its own variable, and each round starts with a fresh one inside the body.
        for (int i = 0; i < 2; i++) {
            int inner = 0;
            inner += i + 1;
            System.out.print(inner + " ");
        }
        for (int i = 7; i < 9; i++) {
            String inner = "i" + i;
            System.out.print(inner + " ");
        }
        System.out.println();

        // Changing the counter inside the body.
        for (int i = 0; i < 20; i++) {
            System.out.print(i + " ");
            if (i > 2) i += i;
        }
        System.out.println();
        int low = 0;
        int high = 100;
        int guesses = 0;
        while (low < high) {
            int middle = (low + high) / 2;
            if (middle < 37) low = middle + 1;
            else high = middle;
            guesses++;
        }
        System.out.println("found " + low + " after " + guesses + " guesses");

        System.out.println("first divisors " + firstDivisor(91) + " " + firstDivisor(97));
        int[][] grid = {{1, 2, 3}, {4, 5, 6}, {7, 8, 9}};
        System.out.println("find " + find(grid, 6) + " " + find(grid, 7) + " " + find(grid, 10));
        long total = 0;
        for (int i = 0; i < 1000; i++) for (int j = 0; j < 1000; j++) total += i ^ j;
        System.out.println("total " + total);
    }
}
