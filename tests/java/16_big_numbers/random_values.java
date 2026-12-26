// style: class
import java.math.*;
import java.util.*;

// Large and small random numbers through everything that has a short way for some of them.
public class Main {
    static BigDecimal make(Random random) {
        return switch (random.nextInt(4)) {
            case 0 -> new BigDecimal(BigInteger.valueOf(random.nextInt(2001) - 1000), random.nextInt(8));
            case 1 -> new BigDecimal(BigInteger.valueOf(random.nextLong()), random.nextInt(40) - 10);
            case 2 -> new BigDecimal(new BigInteger(random.nextInt(200), random).negate(), random.nextInt(30));
            default -> new BigDecimal(BigInteger.valueOf(random.nextLong() >> random.nextInt(63)), random.nextInt(20));
        };
    }

    public static void main(String[] args) {
        Random random = new Random(5);
        long hash = 0;
        for (int i = 0; i < 1500; i++) {
            int bits = 65 + random.nextInt(1200);
            BigInteger m = new BigInteger(bits, random).setBit(bits), b = new BigInteger(bits + 20, random), e = new BigInteger(1 + random.nextInt(i % 20 == 0 ? 300 : 40), random);
            if (i % 5 != 0) m = m.setBit(0);
            BigInteger power = b.modPow(e, m);
            hash = hash * 31 + power.hashCode();
            if (i % 300 == 0) System.out.println(power);
        }
        System.out.println(hash);
        for (int i = 0; i < 4000; i++) {
            BigInteger common = new BigInteger(random.nextInt(300), random), a = new BigInteger(random.nextInt(800), random).multiply(common), b = new BigInteger(random.nextInt(800), random).multiply(common);
            if (i % 7 == 0) b = a.add(BigInteger.valueOf(random.nextInt(5)));
            if (i % 11 == 0) b = a.shiftRight(random.nextInt(70)).setBit(3);
            if (i % 3 == 0) a = a.negate();
            BigInteger gcd = a.gcd(b);
            hash = hash * 31 + gcd.hashCode();
            if (b.signum() != 0) for (BigInteger part : a.divideAndRemainder(b)) hash = hash * 31 + part.hashCode();
        }
        System.out.println(hash);
        for (int i = 0; i < 40000; i++) {
            BigDecimal a = make(random), b = make(random);
            int scale = random.nextInt(25);
            RoundingMode how = RoundingMode.values()[random.nextInt(7)];
            BigDecimal rounded = a.setScale(scale, how), divided = b.signum() == 0 ? a : a.divide(b, scale, how);
            hash = hash * 31 + a.compareTo(b);
            hash = hash * 31 + a.compareTo(a.setScale(Math.max(a.scale(), 0) + random.nextInt(19)));
            hash = hash * 31 + a.toString().hashCode();
            hash = hash * 31 + a.toPlainString().hashCode();
            hash = hash * 31 + rounded.toString().hashCode();
            hash = hash * 31 + divided.toString().hashCode();
            hash = hash * 31 + a.multiply(b).round(new MathContext(1 + random.nextInt(30), how)).toString().hashCode();
            if (new BigDecimal(a.toString()).compareTo(a) != 0) System.out.println("wrong: " + a);
            if (i % 2000 == 0) System.out.println(a + " " + b + " " + rounded + " " + divided + " " + hash);
        }
        for (String text : new String[] {"0", "-0", "+5", ".5", "5.", "-.5", "00.10", "-12.340", "1e3", "1E-9", "0.0000001", "0.000001", "123456789012345678", "-12345678901234567", "1234567890.12345678", "", ".", "-", "+.", "1..2", "1.2.3", "a", "1a", " 1", "1 ", "--1", "1.-2", "\u0663"}) {
            try {
                BigDecimal d = new BigDecimal(text);
                System.out.println(text + " " + d + " " + d.toPlainString() + " " + d.scale() + " " + d.unscaledValue());
            } catch (NumberFormatException e) {
                System.out.println(text + " is wrong");
            }
        }
    }
}
