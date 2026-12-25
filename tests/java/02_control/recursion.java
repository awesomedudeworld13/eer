// style: class
public class Recursion {
    static int calls = 0;

    static long factorial(int n) {
        return n <= 1 ? 1 : n * factorial(n - 1);
    }

    static int fib(int n) {
        calls++;
        if (n < 2) return n;
        return fib(n - 1) + fib(n - 2);
    }

    static int gcd(int a, int b) {
        return b == 0 ? a : gcd(b, a % b);
    }

    static long power(long base, int exponent) {
        if (exponent == 0) return 1;
        long half = power(base, exponent / 2);
        return exponent % 2 == 0 ? half * half : half * half * base;
    }

    static int ackermann(int m, int n) {
        if (m == 0) return n + 1;
        if (n == 0) return ackermann(m - 1, 1);
        return ackermann(m - 1, ackermann(m, n - 1));
    }

    static int mcCarthy(int n) {
        return n > 100 ? n - 10 : mcCarthy(mcCarthy(n + 11));
    }

    static int hanoi(int disks, char from, char to, char over, boolean show) {
        if (disks == 0) return 0;
        int moves = hanoi(disks - 1, from, over, to, show);
        if (show) System.out.print(disks + ":" + from + to + " ");
        return moves + 1 + hanoi(disks - 1, over, to, from, show);
    }

    static boolean isPalindrome(String s) {
        if (s.length() < 2) return true;
        return s.charAt(0) == s.charAt(s.length() - 1) && isPalindrome(s.substring(1, s.length() - 1));
    }

    static String reverse(String s) {
        return s.isEmpty() ? "" : reverse(s.substring(1)) + s.charAt(0);
    }

    static String toBase(int n, int base) {
        String digit = "" + "0123456789abcdef".charAt(n % base);
        return n < base ? digit : toBase(n / base, base) + digit;
    }

    static int digitSum(int n) {
        return n == 0 ? 0 : n % 10 + digitSum(n / 10);
    }

    static int sumTo(int n) {
        if (n == 0) return 0;
        return n + sumTo(n - 1);
    }

    static int search(int[] sorted, int wanted, int from, int to) {
        if (from > to) return -1;
        int middle = (from + to) / 2;
        if (sorted[middle] == wanted) return middle;
        if (sorted[middle] < wanted) return search(sorted, wanted, middle + 1, to);
        return search(sorted, wanted, from, middle - 1);
    }

    static int max(int[] a, int from) {
        if (from == a.length - 1) return a[from];
        int rest = max(a, from + 1);
        return a[from] > rest ? a[from] : rest;
    }

    static void permute(char[] letters, int fixed) {
        if (fixed == letters.length) {
            System.out.print(new String(letters) + " ");
            return;
        }
        for (int i = fixed; i < letters.length; i++) {
            char t = letters[fixed];
            letters[fixed] = letters[i];
            letters[i] = t;
            permute(letters, fixed + 1);
            letters[i] = letters[fixed];
            letters[fixed] = t;
        }
    }

    static int subsets(int[] a, int i, int left) {
        if (left == 0) return 1;
        if (i == a.length || left < 0) return 0;
        return subsets(a, i + 1, left - a[i]) + subsets(a, i + 1, left);
    }

    static int fill(char[][] map, int r, int c) {
        if (r < 0 || c < 0 || r >= map.length || c >= map[r].length || map[r][c] != '.') return 0;
        map[r][c] = '~';
        return 1 + fill(map, r - 1, c) + fill(map, r + 1, c) + fill(map, r, c - 1) + fill(map, r, c + 1);
    }

    static void countdown(int n) {
        if (n == 0) {
            System.out.print("go ");
            return;
        }
        System.out.print(n + "> ");
        countdown(n - 1);
        System.out.print("<" + n + " ");
    }

    public static void main(String[] args) {
        System.out.println("factorial " + factorial(0) + " " + factorial(5) + " " + factorial(20));
        System.out.println("fib " + fib(20) + " in " + calls + " calls");
        System.out.println("gcd " + gcd(1071, 462) + " " + gcd(17, 5) + " " + gcd(0, 9));
        System.out.println("power " + power(2, 40) + " " + power(3, 13) + " " + power(-2, 5) + " " + power(7, 0));
        System.out.println("ackermann " + ackermann(2, 3) + " " + ackermann(3, 3));
        System.out.println("mcCarthy " + mcCarthy(1) + " " + mcCarthy(99) + " " + mcCarthy(150));
        System.out.println("moves " + hanoi(3, 'A', 'C', 'B', true));
        System.out.println("moves for ten " + hanoi(10, 'A', 'C', 'B', false));
        System.out.println("palindrome " + isPalindrome("racecar") + " " + isPalindrome("abca") + " " + isPalindrome(""));
        System.out.println("reverse " + reverse("recursion"));
        System.out.println("base " + toBase(255, 2) + " " + toBase(255, 16) + " " + toBase(0, 2) + " " + toBase(12345, 7));
        System.out.println("digit sum " + digitSum(987654321));
        System.out.println("deep " + sumTo(5000));
        int[] sorted = {1, 3, 5, 7, 9, 11, 13};
        System.out.println("search " + search(sorted, 11, 0, 6) + " " + search(sorted, 1, 0, 6) + " " + search(sorted, 4, 0, 6));
        System.out.println("max " + max(new int[] {4, 8, 15, 16, 23, 42, 3}, 0));
        permute("abc".toCharArray(), 0);
        System.out.println();
        System.out.println("subsets of 10: " + subsets(new int[] {1, 2, 3, 4, 5, 6}, 0, 10));
        char[][] map = {"..#..".toCharArray(), ".##..".toCharArray(), "#..#.".toCharArray()};
        System.out.println("filled " + fill(map, 0, 0) + " " + fill(map, 0, 4) + " " + fill(map, 2, 1) + " " + fill(map, 0, 0));
        for (char[] row : map) System.out.println(row);
        countdown(3);
        System.out.println();
    }
}
