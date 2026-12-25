// style: class
/** Exact arithmetic, kinds of division, bits, neighbours of floating point numbers, reading numbers. */
public class NumberFunctions {
    interface Call {
        Object run();
    }

    static StringBuilder line = new StringBuilder();

    static void add(Call call) {
        try {
            line.append(call.run()).append(' ');
        } catch (ArithmeticException e) {
            line.append(e.getMessage()).append(' ');
        }
    }

    static void end() {
        System.out.println(line);
        line.setLength(0);
    }

    static void ints(int a, int b) {
        line.append(a + " " + b + ": ");
        add(() -> Math.addExact(a, b));
        add(() -> Math.subtractExact(a, b));
        add(() -> Math.multiplyExact(a, b));
        add(() -> Math.divideExact(a, b));
        add(() -> Math.floorDivExact(a, b));
        add(() -> Math.floorDiv(a, b));
        add(() -> Math.floorMod(a, b));
        add(() -> Math.ceilDiv(a, b));
        add(() -> Math.ceilMod(a, b));
        add(() -> Math.multiplyFull(a, b));
        add(() -> Integer.divideUnsigned(a, b));
        add(() -> Integer.remainderUnsigned(a, b));
        add(() -> Integer.compareUnsigned(a, b));
        add(() -> Integer.rotateLeft(a, b));
        end();
    }

    static void ints(int a) {
        line.append(a + ": ");
        add(() -> Math.incrementExact(a));
        add(() -> Math.decrementExact(a));
        add(() -> Math.negateExact(a));
        add(() -> Math.absExact(a));
        add(() -> Integer.toString(a, 7) + " " + Integer.toUnsignedString(a, 16) + " " + Integer.toUnsignedString(a));
        add(() -> Integer.reverse(a) + " " + Integer.highestOneBit(a) + " " + Integer.lowestOneBit(a));
        add(() -> Integer.numberOfLeadingZeros(a) + " " + Integer.numberOfTrailingZeros(a) + " " + Integer.bitCount(a));
        end();
    }

    static void longs(long a, long b) {
        line.append(a + " " + b + ": ");
        add(() -> Math.addExact(a, b));
        add(() -> Math.subtractExact(a, b));
        add(() -> Math.multiplyExact(a, b));
        add(() -> Math.divideExact(a, b));
        add(() -> Math.floorDiv(a, b));
        add(() -> Math.floorMod(a, b));
        add(() -> Math.ceilDiv(a, b));
        add(() -> Math.ceilMod(a, b));
        add(() -> Math.multiplyHigh(a, b));
        add(() -> Math.unsignedMultiplyHigh(a, b));
        add(() -> Long.divideUnsigned(a, b));
        add(() -> Long.remainderUnsigned(a, b));
        end();
    }

    static void longs(long a) {
        line.append(a + ": ");
        add(() -> Math.toIntExact(a));
        add(() -> Math.incrementExact(a));
        add(() -> Math.negateExact(a));
        add(() -> Math.absExact(a));
        add(() -> Math.multiplyExact(a, 1000000007));
        add(() -> Math.floorMod(a, 7));
        add(() -> Long.toString(a, 36) + " " + Long.toUnsignedString(a, 8) + " " + Long.toUnsignedString(a));
        add(() -> Long.reverse(a) + " " + Long.bitCount(a) + " " + Long.highestOneBit(a));
        end();
    }

    static void doubles(double a) {
        float f = (float) a;
        line.append(a + ": " + Math.round(a) + " " + Math.rint(a) + " " + Math.floor(a) + " " + Math.ceil(a) + " ");
        line.append(Math.signum(a) + " " + Math.ulp(a) + " " + Math.nextUp(a) + " " + Math.nextDown(a) + " ");
        line.append(Math.getExponent(a) + " " + Math.scalb(a, 3) + " " + Math.scalb(a, -30) + " " + Math.sqrt(a) + " ");
        line.append(Math.toRadians(a) + " " + Math.toDegrees(a) + " " + Double.toHexString(a) + " " + (int) a);
        end();
        line.append(f + ": " + Math.round(f) + " " + Math.signum(f) + " " + Math.ulp(f) + " " + Math.nextUp(f) + " ");
        line.append(Math.nextDown(f) + " " + Math.getExponent(f) + " " + Math.scalb(f, 3) + " " + Float.toHexString(f));
        line.append(" " + Float.floatToIntBits(f) + " " + Float.isFinite(f) + " " + Float.hashCode(f));
        end();
    }

    static void doubles(double a, double b) {
        line.append(a + " " + b + ": " + Math.max(a, b) + " " + Math.min(a, b) + " " + Math.copySign(a, b) + " ");
        line.append(Math.IEEEremainder(a, b) + " " + Math.nextAfter(a, b) + " " + Math.nextAfter((float) a, b) + " ");
        line.append(a % b + " " + Double.compare(a, b) + " " + Math.fma(a, b, 1.0));
        if (Math.abs(a) == 1 || b == 0) line.append(" " + Math.pow(a, b));
        end();
    }

    static long seed = 99;

    static long next() {
        seed = seed * 6364136223846793005L + 1442695040888963407L;
        return seed ^ (seed >>> 29);
    }

    public static void main(String[] args) {
        int[] ints = {0, 1, -1, 7, -8, Integer.MAX_VALUE, Integer.MIN_VALUE, Integer.MIN_VALUE + 1, 65536, -65537};
        for (int a : ints) {
            ints(a);
            for (int b : ints) ints(a, b);
        }
        long[] longs = {0, 1, -1, 5, 1L << 31, -(1L << 31) - 1, Long.MAX_VALUE, Long.MIN_VALUE, 3037000500L};
        for (long a : longs) {
            longs(a);
            for (long b : longs) longs(a, b);
        }
        double[] doubles = {
            0.0, -0.0, 0.5, -0.5, 1.5, 2.5, -2.5, 0.49999999999999994, 4503599627370497.0, 9007199254740993.0, 1e300,
            Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.MIN_VALUE, Double.MAX_VALUE,
            Double.MIN_NORMAL, -1.0, 3.7, 1e-310,
        };
        for (double a : doubles) {
            doubles(a);
            for (double b : new double[] {0.0, -0.0, 3.0, -0.7, 1e300, Double.NaN, Double.NEGATIVE_INFINITY}) doubles(a, b);
        }

        // Each number stands for the results of 2000 rounds.
        long all = 0;
        for (int i = 1; i <= 40000; i++) {
            long bits = next();
            double d = Double.longBitsToDouble(bits);
            float f = Float.intBitsToFloat((int) bits);
            String large = (next() >>> 40) + "." + (next() >>> 44) + "e" + (next() >> 58);
            String small = "1." + (next() >>> 1) + "" + (next() >>> 1) + "e-" + (next() >>> 59);
            if (Double.parseDouble(d + "") != d && d == d) System.out.println("wrong " + d);
            String text = d + " " + f + " " + (float) d + " " + Double.toHexString(d) + " " + Double.parseDouble(large)
                + " " + Float.parseFloat(large) + " " + Double.parseDouble(small) + " " + Float.parseFloat(small)
                + " " + Float.parseFloat(Float.toHexString(f));
            all = all * 31 + text.hashCode();
            if (i % 2000 == 0) System.out.println(all);
        }
        System.out.println(StrictMath.sqrt(2) + " " + StrictMath.max(1, 2) + " " + Math.TAU + " " + StrictMath.PI);
        System.out.println(Math.clamp(5000000000L, 1, 100) + " " + Math.clamp(2.5, 1.0, 2.0) + " " + Integer.valueOf("ff", 16));
        System.out.println(Boolean.logicalXor(true, false) + " " + Short.reverseBytes((short) 0x1234) + " "
            + Byte.toUnsignedInt((byte) -1) + " " + Short.toUnsignedInt((short) -1));
    }
}
