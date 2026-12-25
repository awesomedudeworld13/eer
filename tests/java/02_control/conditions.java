// style: class
// if chains, short-circuit logic and nested conditional expressions.
public class Conditions {
    static String trace = "";

    static boolean check(String name, boolean result) {
        trace += name;
        return result;
    }

    static String takeTrace() {
        String t = trace;
        trace = "";
        return t;
    }

    static String grade(int points) {
        if (points >= 90) return "A";
        else if (points >= 80) return "B";
        else if (points >= 70) return "C";
        else if (points >= 60) return "D";
        return "F";
    }

    static String triangle(int a, int b, int c) {
        if (a + b <= c || a + c <= b || b + c <= a) {
            return "impossible";
        } else if (a == b && b == c) {
            return "equilateral";
        } else if (a == b || b == c || a == c) {
            return "isosceles";
        } else {
            return "scalene";
        }
    }

    static boolean isLeap(int year) {
        return year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    }

    static String size(int n) {
        return n < 0 ? "negative" : n == 0 ? "zero" : n < 10 ? "small" : n < 100 ? "medium" : "large";
    }

    static int median(int a, int b, int c) {
        return a > b ? (b > c ? b : a > c ? c : a) : (a > c ? a : b > c ? c : b);
    }

    static int dangling(int a, int b) {
        int result = 0;
        if (a > 0)
            if (b > 0)
                result = 1;
            else // belongs to the inner if
                result = 2;
        return result;
    }

    public static void main(String[] args) {
        for (int p : new int[] {100, 90, 89, 75, 60, 59, 0}) System.out.print(p + grade(p) + " ");
        System.out.println();
        System.out.println(triangle(3, 3, 3) + " " + triangle(3, 4, 3) + " " + triangle(3, 4, 5) + " " + triangle(1, 2, 3));
        System.out.println(isLeap(2000) + " " + isLeap(1900) + " " + isLeap(2024) + " " + isLeap(2023));
        for (int n : new int[] {-5, 0, 7, 42, 100}) System.out.print(size(n) + " ");
        System.out.println();
        System.out.println(median(1, 2, 3) + " " + median(3, 1, 2) + " " + median(2, 3, 1) + " " + median(5, 5, 1));
        System.out.println(dangling(1, 1) + " " + dangling(1, 0) + " " + dangling(0, 1) + " " + dangling(0, 0));

        boolean[] both = {false, true};
        for (boolean a : both) {
            for (boolean b : both) {
                System.out.println(a + " " + b + ": and " + (a && b) + ", or " + (a || b) + ", xor " + (a ^ b)
                    + ", equal " + (a == b) + ", nand " + !(a && b) + ", implies " + (!a || b)
                    + ", de morgan " + (!(a && b) == (!a || !b)));
            }
        }

        boolean r = check("a", false) && check("b", true);
        System.out.println(r + " " + takeTrace());
        r = check("a", true) || check("b", true);
        System.out.println(r + " " + takeTrace());
        r = check("a", false) && check("b", true) || check("c", true);
        System.out.println(r + " " + takeTrace());
        r = check("a", false) || check("b", true) && check("c", false);
        System.out.println(r + " " + takeTrace());
        r = check("a", false) & check("b", true) | check("c", true);
        System.out.println(r + " " + takeTrace());
        r = !(check("a", true) && !check("b", false));
        System.out.println(r + " " + takeTrace());
        if (check("x", false) || check("y", false)) System.out.println("never");
        else System.out.println("else after " + takeTrace());

        // The left side protects the right one.
        String missing = null;
        String empty = "";
        int zero = 0;
        System.out.println(missing != null && missing.length() > 0);
        System.out.println(missing == null || missing.isEmpty());
        System.out.println(empty != null && empty.isEmpty());
        System.out.println(zero != 0 && 10 / zero > 1);
        int[] none = {};
        System.out.println(none.length > 0 && none[0] == 1);

        // An assignment is an expression too.
        boolean flag = false;
        if (flag = true) System.out.println("flag is now " + flag);
        int value;
        if ((value = 5 * 5) > 20) System.out.println("value " + value);
        int x = 3;
        if (x++ == 3 && x == 4) System.out.println("x " + x);
        if (x++ == 3 && x++ == 5) System.out.println("never");
        System.out.println("x " + x);

        // Exactly one branch assigns the variable.
        final int once;
        if (x > 100) once = 1;
        else if (x > 4) once = 2;
        else once = 3;
        System.out.println("once " + once);
        String label;
        switch (once) {
            case 1: label = "one"; break;
            case 2: label = "two"; break;
            default: label = "many";
        }
        System.out.println(label);

        if (x > 0) ;
        else System.out.println("never");
        if (x > 0) { } else { System.out.println("never"); }
        { int block = 1; System.out.println("block " + block); }
        { int block = 2; System.out.println("block " + block); }

        for (int i = 1; i <= 16; i++) {
            if (i % 15 == 0) System.out.print("FizzBuzz ");
            else if (i % 5 == 0) System.out.print("Buzz ");
            else if (i % 3 == 0) System.out.print("Fizz ");
            else System.out.print(i + " ");
        }
        System.out.println();
        int max = x > once ? x : once;
        x = x > 5 ? 5 : x + 1;
        System.out.println(max + " " + x + " " + (x > 4 ? "big" : "small") + (x == 5 ? "!" : "?"));
        System.out.println((x < 3 ? "low" : "high").length() + (x > 3 ? 1 : 2));
    }
}
