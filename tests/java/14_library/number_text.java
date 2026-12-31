import java.util.*;

// Reading decimal numbers, and joining text and numbers.
public class Main {
    static void read(String text) {
        String result;
        try {
            double v = Double.parseDouble(text);
            result = v + " " + Long.toHexString(Double.doubleToLongBits(v));
        } catch (NumberFormatException e) {
            result = "no number";
        }
        System.out.println("[" + text + "] " + result);
    }
    public static void main(String[] args) {
        for (String text : new String[] {"0", "-0", "0.0", "-0.0", "+5", " 7 ", "1.", ".5", ".", "-", "", "-.5", "1e", "1e+", "1e5", "1E-5", "1e+05", "1.5e3.2", "--1",
                "1..2", "1.2.3", "1d", "1.5f", "0x10", "0x1p3", "NaN", "-Infinity", "1 2", "1_000", "é", "12a", "1e22", "1e23", "8.5e22", "123456789012345678",
                "9007199254740993", "9007199254740992.5", "9007199254740993.0000000001", "18446744073709551616", "99999999999999999999", "0.1", "0.3", "2.2250738585072014e-308",
                "2.2250738585072011e-308", "4.9e-324", "2e-324", "1.7976931348623157e308", "1.7976931348623159e308", "1e309", "1e-400", "1e99999", "0e99999", "0.000000000000000000000001",
                "1000000000000000000000000", "3.141592653589793238462643383", "5e-1", "00012.50", "0000000000000000000000001.5", "1e-0", "6.02214076e23", "6.62607015e-34"}) read(text);
        Random random = new Random(5);
        long sum = 0;
        for (int i = 0; i < 100_000; i++) {
            double v = Double.longBitsToDouble(random.nextLong());
            if (!Double.isNaN(v) && Double.parseDouble("" + v) != v) System.out.println("wrong: " + v);
            double small = random.nextInt() / 1000.0 * random.nextInt(1000);
            if (Double.parseDouble("" + small) != small) System.out.println("wrong: " + small);
            String digits = random.nextLong() + "." + random.nextInt(100000) + "e" + (random.nextInt(600) - 300);
            sum = sum * 31 + Double.doubleToLongBits(Double.parseDouble(digits));
        }
        System.out.println(sum);

        String none = null, empty = "", wide = "é€";
        long big = Long.MIN_VALUE;
        for (int n : new int[] {0, 1, 2, 3, 4, 7, 8, 9, 15, 16, 17, 31, 63, 64, 95, 96, 97, 100, 107, 108, 109, 126, 127, 128, 129, 200}) {
            String a = "ab".repeat(n).substring(0, n), b = "x" + n;
            String both = a + n, first = n + a, three = a + wide + a, ends = a + big + b + empty + none, mixed = a + 1.5 + 'c' + true + wide + n + 'é';
            System.out.println(both + "|" + first + "|" + both.length() + " " + three.length() + " " + three.hashCode() + " " + ends + " " + ends.length() + " " + mixed + " " + mixed.length());
            System.out.println(three.indexOf('€') + " " + (three + "z").charAt(three.length()) + " " + (a + b).equals(a + "x" + n) + " " + (a + empty).equals(a));
        }
    }
}
