// style: class
// Shift counts are taken modulo 32 for int and modulo 64 for long.
public class ShiftsBitwise {
    static int shl(int x, int n) { return x << n; }
    static int shr(int x, int n) { return x >> n; }
    static int ushr(int x, int n) { return x >>> n; }
    static long shl(long x, int n) { return x << n; }
    static long shr(long x, int n) { return x >> n; }
    static long ushr(long x, int n) { return x >>> n; }

    static int popCount(int x) {
        int count = 0;
        while (x != 0) {
            x &= x - 1;
            count++;
        }
        return count;
    }

    static boolean isPowerOfTwo(int x) {
        return x > 0 && (x & (x - 1)) == 0;
    }

    static String bits(int x) {
        StringBuilder sb = new StringBuilder();
        for (int i = 31; i >= 0; i--) {
            sb.append((x >> i) & 1);
            if (i % 8 == 0 && i > 0) sb.append('_');
        }
        return sb.toString();
    }

    public static void main(String[] args) {
        int[] counts = {0, 1, 4, 31, 32, 33, 63, 64, -1, -31, 100};
        for (int n : counts) {
            System.out.println("int by " + n + ": " + shl(5, n) + " " + shr(-1000, n) + " " + ushr(-1000, n));
        }
        for (int n : counts) {
            System.out.println("long by " + n + ": " + shl(5L, n) + " " + shr(-1000L, n) + " " + ushr(-1000L, n));
        }
        System.out.println("1 << 31 = " + (1 << 31));
        System.out.println("1 << 32 = " + (1 << 32));
        System.out.println("1L << 32 = " + (1L << 32));
        System.out.println("1L << 63 = " + (1L << 63));
        System.out.println("1L << 64 = " + (1L << 64));
        System.out.println("1 << 33L = " + (1 << 33L));

        System.out.println("-5 / 2 = " + -5 / 2 + ", -5 >> 1 = " + (-5 >> 1) + ", -5 >>> 1 = " + (-5 >>> 1));
        System.out.println("-1 >>> 28 = " + (-1 >>> 28));
        System.out.println("-1L >>> 60 = " + (-1L >>> 60));
        System.out.println("-1 >> 31 = " + (-1 >> 31));
        System.out.println("min >> 31 = " + (Integer.MIN_VALUE >> 31));
        System.out.println("min >>> 31 = " + (Integer.MIN_VALUE >>> 31));

        // Operands smaller than int are widened first, so the sign bits come along.
        byte b = (byte) 0xF0;
        System.out.println("byte = " + b);
        System.out.println("byte >> 2 = " + (b >> 2));
        System.out.println("byte >>> 2 = " + (b >>> 2));
        System.out.println("(byte & 0xFF) >>> 2 = " + ((b & 0xFF) >>> 2));
        b >>>= 2;
        System.out.println("byte >>>= 2 = " + b);
        byte c = 1;
        c <<= 7;
        System.out.println("byte 1 <<= 7 = " + c);
        c <<= 1;
        System.out.println("and once more = " + c);
        short sh = -1;
        sh >>>= 10;
        System.out.println("short -1 >>>= 10 = " + sh);
        sh >>>= 20;
        System.out.println("short >>>= 20 = " + sh);
        int i = 1;
        i <<= 35;
        System.out.println("1 <<= 35 = " + i);
        long l = 1;
        l <<= 35;
        System.out.println("1L <<= 35 = " + l);
        i = -100;
        i >>>= 1L;
        System.out.println("-100 >>>= 1L = " + i);

        int x = 0b1100;
        int y = 0b1010;
        System.out.println("and " + (x & y) + ", or " + (x | y) + ", xor " + (x ^ y) + ", not " + ~x);
        System.out.println("~0 = " + ~0 + ", ~-1 = " + ~-1 + ", ~0L = " + ~0L);
        System.out.println("x & ~y = " + (x & ~y));
        System.out.println("0xFFFFFFFF & 0xFFL = " + (0xFFFFFFFF & 0xFFL));
        System.out.println("-1 & 0xFFFFFFFFL = " + (-1 & 0xFFFFFFFFL));
        System.out.println("-1 | 0L = " + (-1 | 0L));
        System.out.println("'a' ^ ' ' = " + ('a' ^ ' ') + " " + (char) ('a' ^ ' '));

        boolean t = true;
        boolean f = false;
        System.out.println("t & f = " + (t & f) + ", t | f = " + (t | f) + ", t ^ t = " + (t ^ t) + ", t ^ f = " + (t ^ f));

        System.out.println(bits(0));
        System.out.println(bits(-1));
        System.out.println(bits(0x12345678));
        System.out.println(bits(Integer.MIN_VALUE));
        System.out.println(bits(-6));

        for (int v : new int[] {0, 1, 7, 255, 256, -1, Integer.MIN_VALUE, 123456789}) {
            System.out.println(v + ": bits " + popCount(v) + " " + Integer.bitCount(v) + ", power of two " + isPowerOfTwo(v)
                + ", leading " + Integer.numberOfLeadingZeros(v) + ", trailing " + Integer.numberOfTrailingZeros(v)
                + ", highest " + Integer.highestOneBit(v) + ", lowest " + Integer.lowestOneBit(v));
        }
        System.out.println("reverse(1) = " + Integer.reverse(1));
        System.out.println("reverse(6) = " + Integer.reverse(6));
        System.out.println("reverseBytes(0x01020304) = " + Integer.toHexString(Integer.reverseBytes(0x01020304)));
        System.out.println("rotateLeft(0x80000001, 1) = " + Integer.rotateLeft(0x80000001, 1));
        System.out.println("rotateRight(1, 1) = " + Integer.rotateRight(1, 1));
        System.out.println("rotateLeft(1, 33) = " + Integer.rotateLeft(1, 33));
        System.out.println("Long.bitCount(-1) = " + Long.bitCount(-1L));
        System.out.println("Long.numberOfLeadingZeros(1) = " + Long.numberOfLeadingZeros(1L));
        System.out.println("Long.numberOfTrailingZeros(1L << 40) = " + Long.numberOfTrailingZeros(1L << 40));

        // Four bytes packed into an int and taken out again.
        int argb = (200 << 24) | (150 << 16) | (100 << 8) | 50;
        System.out.println("packed " + argb);
        System.out.println("alpha " + (argb >>> 24) + ", signed " + (argb >> 24) + ", red " + (argb >> 16 & 0xFF)
            + ", green " + (argb >> 8 & 0xFF) + ", blue " + (argb & 0xFF));
        long key = (long) -5 << 32 | 7 & 0xFFFFFFFFL;
        System.out.println("key " + key + " -> " + (int) (key >> 32) + ", " + (int) key);
    }
}
