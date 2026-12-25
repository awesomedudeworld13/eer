// style: class
// Whole numbers in String.format and printf.
public class FormatIntegers {
    static void show(String format, long value) {
        System.out.println(format + " of " + value + " = [" + String.format(format, value) + "]");
    }

    static void showInt(String format, int value) {
        System.out.println(format + " of " + value + " = [" + String.format(format, value) + "]");
    }

    public static void main(String[] args) {
        long[] values = {0, 7, 42, -42, 1234567, -1234567, Long.MAX_VALUE, Long.MIN_VALUE};
        String[] formats = {"%d", "%5d", "%-5d", "%05d", "%,d", "%+d", "%,12d", "%-12d", "%012d", "%+,d"};
        for (String format : formats) {
            for (long value : values) show(format, value);
        }

        int[] ints = {0, 1, 10, 255, 4096, -1, -255, Integer.MAX_VALUE, Integer.MIN_VALUE};
        for (String format : new String[] {"%x", "%X", "%o", "%8x", "%-8X", "%08X"}) {
            for (int value : ints) showInt(format, value);
        }

        // Negative numbers show as many digits as their type has.
        System.out.println(String.format("%x %x %x %x", (byte) -1, (short) -1, -1, -1L));
        System.out.println(String.format("%o %o %o", (byte) -8, (short) -8, -8));
        System.out.println(String.format("%d %d %d %d", (byte) -8, (short) -8, -8, -8L));
        Integer boxed = 77;
        Long boxedLong = 78L;
        System.out.println(String.format("%d %d %s", boxed, boxedLong, boxed));
        Integer missing = null;
        System.out.println(String.format("%d %5d| %x", missing, missing, missing));

        // Several values, text around them, and more arguments than needed.
        System.out.println(String.format("%d + %d = %d", 2, 3, 2 + 3));
        System.out.println(String.format("<%3d|%-3d|%03d>", 5, 5, 5));
        System.out.println(String.format("%d", 1, 2, 3));
        System.out.println(String.format("100%%"));
        System.out.println(String.format("%d%% of %d%n", 50, 200).length());
        System.out.println(String.format("no arguments"));
        System.out.println(String.format("%3d%3d%3d", 1, 22, 333));
        System.out.println(String.format("%2d", 12345));
        System.out.println(String.format("%,d %,d %,d %,d", 999, 1000, 999999, 1000000));
        System.out.println(String.format("%08d %08d", 1234, -1234));
        System.out.println(String.format("%,010d", 1234567));

        for (int width = 1; width <= 5; width += 2) {
            System.out.println(String.format("%" + width + "d|%-" + width + "d|%0" + width + "d", 42, 42, 42));
        }
        int hours = 9;
        int minutes = 5;
        int seconds = 0;
        System.out.println(String.format("%02d:%02d:%02d", hours, minutes, seconds));
        int color = 0x00C0FFEE;
        System.out.println(String.format("#%06X %d %d %d", color, color >> 16 & 255, color >> 8 & 255, color & 255));
        for (int i = 1; i <= 1000000; i *= 10) System.out.print(String.format("%9d", i));
        System.out.println();
        System.out.printf("%d-%d%n", 1, 2);
        System.out.printf("%5d%n", Integer.MIN_VALUE);
    }
}
