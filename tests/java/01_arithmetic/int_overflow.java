// style: class
// Integer overflow wraps around silently. A C compiler must not treat it as undefined.
public class IntOverflow {
    static boolean nextIsBigger(int x) {
        return x + 1 > x;
    }

    static boolean nextIsBigger(long x) {
        return x + 1 > x;
    }

    static int factorial(int n) {
        int result = 1;
        for (int i = 2; i <= n; i++) result *= i;
        return result;
    }

    static long longFactorial(int n) {
        long result = 1;
        for (int i = 2; i <= n; i++) result *= i;
        return result;
    }

    static int hash(String s) {
        int h = 7;
        for (int i = 0; i < s.length(); i++) h = h * 31 + s.charAt(i);
        return h;
    }

    public static void main(String[] args) {
        int max = Integer.MAX_VALUE;
        int min = Integer.MIN_VALUE;
        System.out.println("int max " + max);
        System.out.println("int min " + min);
        System.out.println("max + 1 = " + (max + 1));
        System.out.println("min - 1 = " + (min - 1));
        System.out.println("-min = " + -min);
        System.out.println("abs(min) = " + Math.abs(min));
        System.out.println("max + max = " + (max + max));
        System.out.println("max * 2 = " + max * 2);
        System.out.println("max * max = " + max * max);
        System.out.println("min * min = " + min * min);
        System.out.println("min * -1 = " + min * -1);
        System.out.println("65536 * 65536 = " + 65536 * 65536);
        System.out.println("46341 * 46341 = " + 46341 * 46341);

        System.out.println("max + 1 > max: " + nextIsBigger(max));
        System.out.println("7 + 1 > 7: " + nextIsBigger(7));
        System.out.println("long max + 1 > max: " + nextIsBigger(Long.MAX_VALUE));
        System.out.println("max as long + 1 > max: " + nextIsBigger((long) max));

        int doublings = 0;
        for (int i = 1; i > 0; i *= 2) doublings++;
        System.out.println("doublings until negative: " + doublings);
        int steps = 0;
        for (int i = max - 4; i > 0; i++) steps++;
        System.out.println("steps until negative: " + steps);
        int down = 0;
        for (int i = min + 2; i < 0; i--) down++;
        System.out.println("steps down until positive: " + down);

        // The multiplication happens in int, before the result is widened.
        long wrong = 1000000 * 1000000;
        long right = 1000000L * 1000000;
        System.out.println("wrong = " + wrong);
        System.out.println("right = " + right);
        long secondsPerCentury = 100 * 365 * 24 * 60 * 60;
        System.out.println("seconds per century, in int: " + secondsPerCentury);
        System.out.println("seconds per century, in long: " + 100L * 365 * 24 * 60 * 60);

        for (int n = 11; n <= 18; n++) {
            System.out.println(n + "! = " + factorial(n) + " or " + longFactorial(n));
        }
        System.out.println("20! = " + longFactorial(20));
        System.out.println("21! = " + longFactorial(21));

        long lmax = Long.MAX_VALUE;
        long lmin = Long.MIN_VALUE;
        System.out.println("long max " + lmax);
        System.out.println("long min " + lmin);
        System.out.println("lmax + 1 = " + (lmax + 1));
        System.out.println("lmin - 1 = " + (lmin - 1));
        System.out.println("-lmin = " + -lmin);
        System.out.println("abs(lmin) = " + Math.abs(lmin));
        System.out.println("lmax * 3 = " + lmax * 3);
        System.out.println("max + 1L = " + (max + 1L));

        byte b = Byte.MAX_VALUE;
        b++;
        System.out.println("byte 127 ++ = " + b);
        b--;
        System.out.println("and back = " + b);
        short s = Short.MIN_VALUE;
        s--;
        System.out.println("short -32768 -- = " + s);
        int i = max;
        i++;
        System.out.println("int max ++ = " + i);
        long l = lmin;
        --l;
        System.out.println("-- long min = " + l);

        int low = 2000000000;
        int high = 2100000000;
        System.out.println("(low + high) / 2 = " + (low + high) / 2);
        System.out.println("(low + high) >>> 1 = " + ((low + high) >>> 1));
        System.out.println("low + (high - low) / 2 = " + (low + (high - low) / 2));

        System.out.println("hash of overflow: " + hash("overflow happens here"));
        System.out.println("hash of empty: " + hash(""));
        int seed = 12345;
        for (int k = 0; k < 5; k++) {
            seed = seed * 1103515245 + 12345;
            System.out.println("random step " + k + ": " + seed);
        }
    }
}
