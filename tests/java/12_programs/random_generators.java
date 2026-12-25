// style: top-level
import java.util.*;
import java.util.function.IntSupplier;
import java.util.function.LongUnaryOperator;

// x = x * a + c modulo m
class Congruential {
    private final long a;
    private final long c;
    private final long m;
    private long x;

    Congruential(long a, long c, long m, long seed) {
        this.a = a;
        this.c = c;
        this.m = m;
        x = seed;
    }

    long next() { return x = (a * x + c) % m; }

    double nextDouble() { return (double) next() / m; }

    int period() {
        Map<Long, Integer> seen = new HashMap<>();
        for (int i = 0; ; i++) {
            Integer before = seen.put(next(), i);
            if (before != null) return i - before;
        }
    }
}

class Mersenne {
    private final int[] state = new int[624];
    private int at = 624;

    Mersenne(int seed) {
        state[0] = seed;
        for (int i = 1; i < 624; i++) state[i] = 1812433253 * (state[i - 1] ^ state[i - 1] >>> 30) + i;
    }

    long next() {
        if (at == 624) {
            for (int i = 0; i < 624; i++) {
                int y = state[i] & 0x80000000 | state[(i + 1) % 624] & 0x7fffffff;
                state[i] = state[(i + 397) % 624] ^ y >>> 1 ^ ((y & 1) != 0 ? 0x9908b0df : 0);
            }
            at = 0;
        }
        int y = state[at++];
        y ^= y >>> 11;
        y ^= y << 7 & 0x9d2c5680;
        y ^= y << 15 & 0xefc60000;
        y ^= y >>> 18;
        return y & 0xffffffffL;
    }
}

long splitMix(long seed) {
    long z = seed + 0x9e3779b97f4a7c15L;
    z = (z ^ z >>> 30) * 0xbf58476d1ce4e5b9L;
    z = (z ^ z >>> 27) * 0x94d049bb133111ebL;
    return z ^ z >>> 31;
}

IntSupplier xorShift(int seed) {
    int[] x = {seed};
    return () -> {
        x[0] ^= x[0] << 13;
        x[0] ^= x[0] >>> 17;
        return x[0] ^= x[0] << 5;
    };
}

int hash(String s) {
    int h = 0x811c9dc5;
    for (int i = 0; i < s.length(); i++) h = (h ^ s.charAt(i)) * 16777619;
    return h;
}

int crc32(String s) {
    int crc = -1;
    for (char c : s.toCharArray()) {
        crc ^= c;
        for (int i = 0; i < 8; i++) crc = crc >>> 1 ^ (0xedb88320 & -(crc & 1));
    }
    return ~crc;
}

void shuffle(int[] a, Congruential r) {
    for (int i = a.length - 1; i > 0; i--) {
        int j = (int) (r.next() % (i + 1));
        int t = a[i];
        a[i] = a[j];
        a[j] = t;
    }
}

void main() {
    Congruential small = new Congruential(5, 3, 16, 7);
    StringBuilder sb = new StringBuilder();
    for (int i = 0; i < 18; i++) sb.append(small.next()).append(' ');
    System.out.println(sb + "period " + small.period());
    System.out.println(new Congruential(4, 1, 9, 0).period() + " " + new Congruential(2, 0, 13, 1).period() + " "
        + new Congruential(8121, 28411, 134456, 1).period());

    // The minimal standard: after 10000 steps from 1 the value must be 1043618065.
    Congruential standard = new Congruential(16807, 0, 2147483647, 1);
    long value = 0;
    for (int i = 0; i < 10_000; i++) value = standard.next();
    System.out.println(value + " " + standard.nextDouble());

    Mersenne mersenne = new Mersenne(5489);
    long first = mersenne.next();
    for (int i = 2; i < 10_000; i++) mersenne.next();
    System.out.println(first + " " + mersenne.next());

    LongUnaryOperator mix = this::splitMix;
    System.out.println(splitMix(0) + " " + Long.toHexString(splitMix(1)) + " " + mix.andThen(x -> x >>> 60).applyAsLong(12345));
    IntSupplier xor = xorShift(2463534242L > 0 ? (int) 2463534242L : 0);
    System.out.println(xor.getAsInt() + " " + Integer.toUnsignedString(xor.getAsInt()) + " " + xor.getAsInt());
    System.out.println(Integer.toHexString(hash("")) + " " + Integer.toHexString(hash("foobar")) + " " + hash("eer") + " "
        + Integer.toHexString(crc32("123456789")) + " " + crc32("") + " " + "123456789".hashCode());

    Congruential dice = new Congruential(1664525, 1013904223, 1L << 32, 42);
    int[] counts = new int[7];
    for (int i = 0; i < 60_000; i++) counts[(int) (dice.nextDouble() * 6) + 1]++;
    System.out.println(Arrays.toString(counts));
    int[] cards = new int[20];
    for (int i = 0; i < cards.length; i++) cards[i] = i;
    shuffle(cards, dice);
    System.out.println(Arrays.toString(cards));

    // Pi from random points, and the mean and spread of the numbers
    Congruential points = new Congruential(16807, 0, 2147483647, 2024);
    int inside = 0;
    double sum = 0;
    double squares = 0;
    int n = 100_000;
    for (int i = 0; i < n; i++) {
        double x = points.nextDouble();
        double y = points.nextDouble();
        if (x * x + y * y < 1) inside++;
        sum += x;
        squares += x * x;
    }
    double mean = sum / n;
    System.out.println(4.0 * inside / n + " " + mean + " " + Math.sqrt(squares / n - mean * mean));
}
