// style: class
// Every conversion between primitive types, including the ones that lose information.
public class Casts {
    static void fromDouble(String name, double d) {
        System.out.println(name + " -> long " + (long) d + ", int " + (int) d + ", short " + (short) d
            + ", char " + ((char) d & 0xFFFF) + ", byte " + (byte) d + ", float " + (float) d);
    }

    static void fromFloat(String name, float f) {
        System.out.println(name + "f -> long " + (long) f + ", int " + (int) f + ", short " + (short) f
            + ", char " + ((char) f & 0xFFFF) + ", byte " + (byte) f + ", double " + (double) f);
    }

    static void fromLong(long l) {
        System.out.println(l + "L -> int " + (int) l + ", short " + (short) l + ", char " + ((char) l & 0xFFFF)
            + ", byte " + (byte) l + ", float " + (float) l + ", double " + (double) l);
    }

    static void fromInt(int i) {
        System.out.println(i + " -> short " + (short) i + ", char " + ((char) i & 0xFFFF) + ", byte " + (byte) i
            + ", long " + (long) i + ", float " + (float) i + ", double " + (double) i);
    }

    static void fromShort(short s) {
        System.out.println(s + "s -> char " + ((char) s & 0xFFFF) + ", byte " + (byte) s + ", int " + (int) s
            + ", long " + (long) s + ", float " + (float) s);
    }

    static void fromByte(byte b) {
        System.out.println(b + "b -> char " + ((char) b & 0xFFFF) + ", short " + (short) b + ", int " + (int) b
            + ", unsigned " + (b & 0xFF) + ", double " + (double) b);
    }

    static void fromChar(char c) {
        System.out.println((int) c + "c -> short " + (short) c + ", byte " + (byte) c + ", int " + (int) c
            + ", long " + (long) c + ", float " + (float) c);
    }

    public static void main(String[] args) {
        fromDouble("0.0", 0.0);
        fromDouble("-0.0", -0.0);
        fromDouble("3.99", 3.99);
        fromDouble("-3.99", -3.99);
        fromDouble("65.7", 65.7);
        fromDouble("-1.0", -1.0);
        fromDouble("300.7", 300.7);
        fromDouble("-129.5", -129.5);
        fromDouble("70000.5", 70000.5);
        fromDouble("2147483647.5", 2147483647.5);
        fromDouble("2147483648", 2147483648.0);
        fromDouble("-2147483649", -2147483649.0);
        fromDouble("1e10", 1e10);
        fromDouble("-1e10", -1e10);
        fromDouble("1e30", 1e30);
        fromDouble("-1e30", -1e30);
        fromDouble("1e300", 1e300);
        fromDouble("NaN", Double.NaN);
        fromDouble("Infinity", Double.POSITIVE_INFINITY);
        fromDouble("-Infinity", Double.NEGATIVE_INFINITY);
        fromDouble("MIN_VALUE", Double.MIN_VALUE);
        fromDouble("0.1", 0.1);

        fromFloat("0.1", 0.1f);
        fromFloat("-7.9", -7.9f);
        fromFloat("1e10", 1e10f);
        fromFloat("-1e20", -1e20f);
        fromFloat("16777217", 16777217f);
        fromFloat("NaN", Float.NaN);
        fromFloat("Infinity", Float.POSITIVE_INFINITY);

        fromLong(0L);
        fromLong(-1L);
        fromLong(4294967296L);
        fromLong(4294967295L);
        fromLong(1234567890123456789L);
        fromLong(Long.MAX_VALUE);
        fromLong(Long.MIN_VALUE);
        fromLong(9007199254740993L);

        fromInt(0);
        fromInt(-1);
        fromInt(128);
        fromInt(-129);
        fromInt(32768);
        fromInt(65536);
        fromInt(16777217);
        fromInt(Integer.MAX_VALUE);
        fromInt(Integer.MIN_VALUE);

        fromShort((short) -1);
        fromShort((short) 32767);
        fromShort((short) 200);
        fromByte((byte) -1);
        fromByte((byte) 200);
        fromByte(Byte.MIN_VALUE);
        fromChar('A');
        fromChar('\uffff');

        // Casts bind tighter than the binary operators.
        System.out.println("(int) 3.7 + 0.5 = " + ((int) 3.7 + 0.5));
        System.out.println("(int) (3.7 + 0.5) = " + (int) (3.7 + 0.5));
        System.out.println("(byte) 128 + 1 = " + ((byte) 128 + 1));
        System.out.println("(char) 97 + 1 = " + ((char) 97 + 1));
        System.out.println("(char) (97 + 1) = " + (char) (97 + 1));
        System.out.println("(int) -2.5 = " + (int) -2.5);
        System.out.println("(int) 'x' = " + (int) 'x');
        System.out.println("(short) (byte) 200 = " + (short) (byte) 200);
        System.out.println("(byte) (char) -1 = " + (byte) (char) -1);
        System.out.println("(long) (int) 5000000000L = " + (long) (int) 5000000000L);
        System.out.println("(int) (float) max = " + (int) (float) Integer.MAX_VALUE);
        System.out.println("(int) (double) max = " + (int) (double) Integer.MAX_VALUE);
        System.out.println("(int) (float) 123456789 = " + (int) (float) 123456789);
        System.out.println("(long) (double) Long.MAX_VALUE = " + (long) (double) Long.MAX_VALUE);

        // Widening happens by itself, even when it loses precision.
        float f = 123456789;
        double d = 9007199254740993L;
        long l = 'z';
        int fromConstant = (byte) 'z';
        System.out.println("float f = 123456789 -> " + f);
        System.out.println("double d = 9007199254740993L -> " + d);
        System.out.println("long l = 'z' -> " + l + ", " + fromConstant);

        // A constant that fits needs no cast.
        final int ten = 10;
        byte small = ten * 12;
        char letter = 65;
        short sh = 'a';
        byte fromChar = 'b';
        System.out.println(small + " " + letter + " " + sh + " " + fromChar);
    }
}
