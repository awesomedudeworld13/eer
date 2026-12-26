// style: class
// Whole numbers of any size, with sizes and patterns around the limits of int and long.
import java.math.BigInteger;
import java.util.*;

public class big_integers {
    static long seed = 42;
    static long next() {
        seed = seed * 6364136223846793005L + 1442695040888963407L;
        return seed ^ (seed >>> 29);
    }

    // Often numbers with long runs of ones and zeros, which make carries travel far.
    static BigInteger number(int maxWords) {
        int words = (int) ((next() >>> 1) % maxWords) + 1;
        BigInteger b = BigInteger.ZERO;
        for (int i = 0; i < words; i++) {
            long w = next();
            int kind = (int) ((next() >>> 1) % 5);
            long part = kind == 0 ? 0 : kind == 1 ? 0xFFFFFFFFL : w & 0xFFFFFFFFL;
            b = b.shiftLeft(32).or(BigInteger.valueOf(part));
        }
        return (next() & 1) == 0 ? b : b.negate();
    }

    static long hash = 0;
    static void mix(Object o) { hash = hash * 1000003 + o.toString().hashCode(); }

    static void arithmetic(String name, int count, int size) {
        for (int i = 0; i < count; i++) {
            BigInteger a = number(size), b = number(size), c = number(size / 2 + 1);
            mix(a.add(b));
            mix(a.subtract(b));
            mix(a.multiply(b));
            mix(a.negate());
            if (c.signum() != 0) {
                BigInteger[] parts = a.divideAndRemainder(c);
                mix(parts[0]);
                mix(parts[1]);
                mix(a.mod(c.abs()));
                if (!parts[0].multiply(c).add(parts[1]).equals(a)) System.out.println("wrong: " + a + " / " + c);
            }
            mix(a.and(b));
            mix(a.or(b));
            mix(a.xor(b));
            mix(a.not());
            mix(a.andNot(b));
            int by = (int) ((next() >>> 1) % 200);
            mix(a.shiftLeft(by));
            mix(a.shiftRight(by));
            mix(a.shiftRight(-by));
            mix(a.compareTo(b) + " " + a.equals(b) + " " + a.signum() + " " + a.hashCode());
            mix(a.bitLength() + " " + a.bitCount() + " " + a.getLowestSetBit() + " " + a.testBit(by));
            mix(a.setBit(by));
            mix(a.clearBit(by));
            mix(a.flipBit(by));
            mix(a.doubleValue() + " " + a.floatValue() + " " + a.longValue() + " " + a.intValue());
            mix(a.gcd(b));
            mix(a.abs().sqrt());
            mix(a.max(b) + " " + a.min(b));
            mix(Arrays.toString(a.toByteArray()));
            if (!new BigInteger(a.toByteArray()).equals(a)) System.out.println("wrong bytes: " + a);
            for (int base : new int[] {2, 3, 7, 16, 36}) {
                String text = a.toString(base);
                mix(text);
                if (!new BigInteger(text, base).equals(a)) System.out.println("wrong text: " + a);
            }
            if (!new BigInteger(a.toString()).equals(a)) System.out.println("wrong text: " + a);
        }
        System.out.println(name + " " + hash);
    }

    static void fails(String name, Runnable r) {
        try {
            r.run();
            System.out.println(name + ": nothing");
        } catch (RuntimeException e) {
            System.out.println(name + ": " + e);
        }
    }

    public static void main(String[] args) {
        arithmetic("one or two words", 3000, 2);
        arithmetic("up to 5 words", 3000, 5);
        arithmetic("up to 40 words", 500, 40);
        arithmetic("up to 400 words", 20, 400);

        BigInteger f = BigInteger.ONE;
        for (int i = 2; i <= 50; i++) f = f.multiply(BigInteger.valueOf(i));
        System.out.println(f);
        System.out.println(BigInteger.TWO.pow(200) + " " + BigInteger.TEN.pow(30).negate() + " " + new BigInteger("-7").pow(33));
        System.out.println(new BigInteger("+123") + " " + new BigInteger("-00012") + " " + new BigInteger("ffff", 16) + " " + new BigInteger("-zz", 36));

        BigInteger min = BigInteger.valueOf(Long.MIN_VALUE), max = BigInteger.valueOf(Long.MAX_VALUE);
        System.out.println(min.negate() + " " + min.abs() + " " + max.add(BigInteger.ONE) + " " + min.subtract(BigInteger.ONE));
        System.out.println(min.divide(BigInteger.valueOf(-1)) + " " + min.remainder(BigInteger.valueOf(-1)) + " " + min.multiply(min));
        System.out.println(min.bitLength() + " " + max.bitLength() + " " + min.negate().negate().equals(min) + " " + min.not());
        System.out.println(min.gcd(min) + " " + BigInteger.ZERO.gcd(min) + " " + BigInteger.ZERO.getLowestSetBit());

        // Modular arithmetic
        BigInteger p = new BigInteger("170141183460469231731687303715884105727"), g = BigInteger.valueOf(3);
        System.out.println(g.modPow(p.subtract(BigInteger.ONE), p) + " " + g.modPow(new BigInteger("123456789012345678901234567890"), p));
        System.out.println(g.modInverse(p) + " " + g.modInverse(p).multiply(g).mod(p) + " " + g.modPow(BigInteger.valueOf(-5), p));
        System.out.println(BigInteger.valueOf(-17).modPow(BigInteger.valueOf(1001), BigInteger.valueOf(1_000_000_007)));
        System.out.println(BigInteger.valueOf(-17).modInverse(BigInteger.valueOf(1_000_000_007)) + " " + g.modInverse(BigInteger.ONE));
        System.out.println(p.isProbablePrime(50) + " " + p.add(BigInteger.TWO).isProbablePrime(50));
        StringBuilder primes = new StringBuilder();
        for (int i = 0; i < 12000; i++) {
            if (BigInteger.valueOf(i).isProbablePrime(30)) primes.append(i).append(' ');
        }
        System.out.println(primes.toString().hashCode() + " " + primes.length());
        System.out.println(BigInteger.valueOf(561).isProbablePrime(20) + " " + BigInteger.valueOf(3215031751L).isProbablePrime(20));
        System.out.println(new BigInteger("1000000000000000000000").nextProbablePrime() + " " + BigInteger.ZERO.nextProbablePrime());

        // In collections, as fields that can be null, and in streams
        BigInteger none = null;
        System.out.println(none == null ? "nothing " + none : "something");
        BigInteger[] table = new BigInteger[4];
        table[1] = BigInteger.TEN;
        System.out.println(Arrays.toString(table) + " " + (table[1] != null));
        Map<BigInteger, String> names = new TreeMap<>();
        names.put(max.multiply(max), "large");
        names.put(BigInteger.valueOf(5), "five");
        names.put(min.multiply(max), "small");
        System.out.println(names + " " + names.get(new BigInteger("5")));
        List<BigInteger> list = new ArrayList<>(List.of(max, f, BigInteger.ZERO, min, f.negate()));
        Collections.sort(list);
        System.out.println(list + " " + Collections.max(list).equals(f) + " " + list.indexOf(BigInteger.ZERO));
        System.out.println(list.stream().reduce(BigInteger.ZERO, BigInteger::add) + " " + new HashSet<>(list).contains(f));
        Object o = f;
        System.out.println((o instanceof BigInteger b ? b.bitLength() : -1) + " " + o.equals(f) + " " + f.equals(5) + " " + o.hashCode());
        System.out.println(String.format("%d %,d %030d %x %+d %(d", max.pow(2), f, BigInteger.TEN, max.pow(2), BigInteger.TEN, min.multiply(max)));

        fails("zero", () -> BigInteger.ONE.divide(BigInteger.ZERO));
        fails("rest", () -> f().remainder(BigInteger.ZERO));
        fails("mod", () -> BigInteger.ONE.mod(BigInteger.valueOf(-3)));
        fails("pow", () -> BigInteger.ONE.pow(-1));
        fails("inverse", () -> BigInteger.valueOf(6).modInverse(BigInteger.valueOf(9)));
        fails("text", () -> new BigInteger("12x4"));
        fails("empty", () -> new BigInteger(""));
        fails("sign", () -> new BigInteger("-"));
        fails("signs", () -> new BigInteger("1-2"));
        fails("root", () -> BigInteger.valueOf(-4).sqrt());
        fails("long", () -> f().longValueExact());
        fails("int", () -> BigInteger.valueOf(1L << 31).intValueExact());
        fails("bit", () -> BigInteger.ONE.testBit(-1));
        System.out.println(BigInteger.valueOf(-(1L << 31)).intValueExact() + " " + max.longValueExact());
    }
    static BigInteger f() { return BigInteger.TWO.pow(77); }
}
