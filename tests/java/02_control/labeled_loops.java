// style: class
// uses: labelled block
public class LabeledLoops {
    static boolean isPrime(int n) {
        for (int i = 2; i * i <= n; i++) if (n % i == 0) return false;
        return n > 1;
    }

    public static void main(String[] args) {
        outer:
        for (int i = 0; i < 4; i++) {
            for (int j = 0; j < 4; j++) {
                if (j == 2) continue outer;
                if (i == 2) break outer;
                System.out.print(i + "" + j + " ");
            }
            System.out.println("never reached");
        }
        System.out.println("after outer");

        // Three levels, leaving to the middle and to the top.
        int visits = 0;
        a:
        for (int x = 0; x < 5; x++) {
            b:
            for (int y = 0; y < 5; y++) {
                for (int z = 0; z < 5; z++) {
                    visits++;
                    if (z == 3) continue b;
                    if (y == 3) continue a;
                    if (x == 3) break a;
                    if (x + y + z == 5) break b;
                }
            }
            System.out.print("[" + x + "] ");
        }
        System.out.println("visits " + visits);

        // `continue label` in a while loop jumps back to its condition.
        int n = 0;
        search:
        while (n < 30) {
            n++;
            int d = 2;
            while (d < n) {
                if (n % d == 0) continue search;
                d++;
            }
            System.out.print(n + " ");
        }
        System.out.println("n = " + n);

        // In a do loop as well, where the condition may then end the loop.
        int round = 0;
        again:
        do {
            round++;
            for (int i = 0; i < 3; i++) {
                if (i == round) continue again;
                System.out.print(round + ":" + i + " ");
            }
            System.out.print("full ");
        } while (round < 4);
        System.out.println("rounds " + round);

        // A plain break inside a switch leaves the switch; continue and labels reach the loop.
        String text = "a1 b2;c3!d4";
        int letters = 0;
        int digits = 0;
        int other = 0;
        scan:
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            switch (c) {
                case ' ':
                case ';':
                    continue;
                case '!':
                    break scan;
                default:
                    if (Character.isDigit(c)) {
                        digits++;
                        break;
                    }
                    letters++;
            }
            other++;
        }
        System.out.println("letters " + letters + ", digits " + digits + ", other " + other);

        // break also leaves a labelled block that is not a loop.
        for (int value = 0; value < 4; value++) {
            check: {
                if (value == 0) break check;
                System.out.print("positive ");
                if (value % 2 == 1) break check;
                System.out.print("even ");
            }
            System.out.println("value " + value);
        }

        // Labels have their own names, apart from variables and methods.
        int row = 7;
        row:
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) {
                if (i == j) continue row;
                row += i * j + 1;
            }
        }
        System.out.println("row " + row);
        row:
        for (int i : new int[] {1, 2, 3}) {
            for (String s : new String[] {"x", "y"}) {
                if (i == 2) continue row;
                if (i == 3 && s.equals("y")) break row;
                System.out.print(s + i + " ");
            }
        }
        System.out.println();

        int count = 0;
        int twins = 0;
        primes:
        for (int p = 3; ; p += 2) {
            if (!isPrime(p)) continue;
            count++;
            if (isPrime(p + 2)) {
                twins++;
                if (twins == 8) {
                    System.out.println("eighth twin prime " + p + " after " + count + " odd primes");
                    break primes;
                }
            }
        }
    }
}
