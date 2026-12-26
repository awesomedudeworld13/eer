// style: class
// Exact numbers with a fraction.
import java.math.*;
import java.util.*;

public class big_decimals {
    static long seed = 7;
    static long next() {
        seed = seed * 6364136223846793005L + 1442695040888963407L;
        return (seed ^ (seed >>> 29)) >>> 1;
    }
    static BigDecimal number() {
        int words = (int) (next() % 4);
        BigInteger digits = BigInteger.valueOf(next() % (words == 0 ? 1000 : Long.MAX_VALUE));
        for (int i = 1; i < words; i++) digits = digits.multiply(BigInteger.valueOf(next() % 2 == 0 ? 1000000000000000L : next()));
        return new BigDecimal(next() % 2 == 0 ? digits : digits.negate(), (int) (next() % 40) - 10);
    }

    static long hash = 0;
    static void mix(Object o) { hash = hash * 1000003 + o.toString().hashCode(); }

    static void fails(String name, Runnable r) {
        try {
            r.run();
            System.out.println(name + ": nothing");
        } catch (RuntimeException e) {
            System.out.println(name + ": " + e);
        }
    }

    public static void main(String[] args) {
        for (int round = 0; round < 6; round++) {
            for (int i = 0; i < 1000; i++) {
                BigDecimal a = number(), b = number();
                mix(a);
                mix(a.toPlainString());
                mix(a.add(b));
                mix(a.subtract(b));
                mix(a.multiply(b));
                mix(a.negate() + " " + a.abs() + " " + a.signum() + " " + a.scale() + " " + a.precision() + " " + a.unscaledValue());
                mix(a.compareTo(b) + " " + a.max(b).equals(b.max(a)) + " " + a.equals(a));
                mix(a.stripTrailingZeros());
                mix(a.toBigInteger() + " " + a.longValue() + " " + a.intValue());
                mix(a.doubleValue() + " " + a.floatValue());
                mix(a.movePointLeft(i % 7) + " " + a.movePointRight(i % 5) + " " + a.scaleByPowerOfTen(i % 9 - 4));
                mix(a.pow(i % 5));
                RoundingMode mode = RoundingMode.values()[i % 7];
                int places = (int) (next() % 30) - 5;
                mix(a.setScale(places, mode));
                MathContext how = new MathContext(1 + (int) (next() % 30), mode);
                mix(a.round(how));
                mix(a.add(b, how));
                if (b.signum() != 0) {
                    mix(a.divide(b, places, mode));
                    mix(a.divide(b, how));
                    mix(a.divide(b, MathContext.DECIMAL128));
                    mix(a.remainder(b));
                    mix(a.divideToIntegralValue(b));
                }
                mix(a.abs().sqrt(new MathContext(1 + i % 20, RoundingMode.HALF_UP)));
                mix(String.format("%.3f|%,.1f|%12.0f|%s", a, b, a, a));
                if (!new BigDecimal(a.toString()).equals(a)) System.out.println("wrong text: " + a);
            }
            System.out.println(hash);
        }

        for (String s : new String[] {"0", "0.00", "1", "-1.50", "100", "1E3", "1.23E-10", "0.000001", "0.0000001", "123.4e5", "-.5", "5.", "0E7"}) {
            BigDecimal d = new BigDecimal(s);
            System.out.println(s + " -> " + d + " " + d.toPlainString() + " " + d.scale() + " " + d.precision() + " " + d.stripTrailingZeros());
        }
        for (RoundingMode mode : RoundingMode.values()) {
            StringBuilder line = new StringBuilder(mode + ":");
            for (String s : new String[] {"5.5", "2.5", "1.6", "1.1", "1.0", "-1.0", "-1.1", "-1.6", "-2.5", "-5.5"}) {
                try {
                    line.append(' ').append(new BigDecimal(s).setScale(0, mode));
                } catch (ArithmeticException e) {
                    line.append(" (").append(e.getMessage()).append(')');
                }
            }
            System.out.println(line);
        }

        BigDecimal one = BigDecimal.ONE, three = new BigDecimal(3), eight = new BigDecimal("8.0");
        System.out.println(one.divide(eight) + " " + new BigDecimal("6.00").divide(three) + " " + BigDecimal.TEN.divide(new BigDecimal("0.0004")));
        System.out.println(one.divide(three, 5, RoundingMode.HALF_UP) + " " + one.divide(three, MathContext.DECIMAL64) + " " + one.divide(three, RoundingMode.UP));
        System.out.println(BigDecimal.valueOf(0.1) + " " + BigDecimal.valueOf(100.0) + " " + BigDecimal.valueOf(1234, 2) + " " + BigDecimal.valueOf(5));
        System.out.println(new BigDecimal(0.1) + " " + new BigDecimal(-2.5) + " " + new BigDecimal(1e23) + " " + new BigDecimal(3));
        System.out.println(new BigDecimal("2").sqrt(new MathContext(50)) + " " + new BigDecimal("0.25").sqrt(MathContext.DECIMAL32) + " " + new BigDecimal("16.0000").sqrt(MathContext.UNLIMITED));
        System.out.println(new BigDecimal("10").equals(new BigDecimal("10")) + " " + new BigDecimal("1.0").compareTo(new BigDecimal("1.00")));
        System.out.println(Arrays.toString(new BigDecimal("17.5").divideAndRemainder(new BigDecimal("-3"))) + " " + new BigDecimal("12.34").ulp());
        System.out.println(MathContext.DECIMAL32 + " | " + new MathContext(5) + " " + new BigDecimal("123456789.987", new MathContext(6)));

        // Money
        BigDecimal balance = new BigDecimal("1000.00"), rate = new BigDecimal("0.0425");
        for (int year = 1; year <= 10; year++) {
            balance = balance.add(balance.multiply(rate)).setScale(2, RoundingMode.HALF_EVEN);
        }
        System.out.println(balance + " " + String.format("%.2f %,.2f %10.1f|%-10.1f|%010.3f|%+.0f|%e|%.4g", balance, balance, balance, balance, balance, balance, balance, balance));

        BigDecimal[] sums = new BigDecimal[2];
        System.out.println(Arrays.toString(sums));
        List<BigDecimal> prices = new ArrayList<>(List.of(new BigDecimal("3.10"), new BigDecimal("-2"), new BigDecimal("3.1"), BigDecimal.ZERO));
        System.out.println(prices.stream().reduce(BigDecimal.ZERO, BigDecimal::add) + " " + Collections.min(prices));
        prices.sort(Comparator.reverseOrder());
        System.out.println(prices);

        fails("third", () -> BigDecimal.ONE.divide(new BigDecimal(3)));
        fails("zero", () -> BigDecimal.ONE.divide(BigDecimal.ZERO));
        fails("zeros", () -> BigDecimal.ZERO.divide(BigDecimal.ZERO));
        fails("rounding", () -> new BigDecimal("1.25").setScale(1));
        fails("exact", () -> new BigDecimal("1.5").toBigIntegerExact());
        fails("root", () -> new BigDecimal("-1").sqrt(MathContext.DECIMAL32));
        fails("inexact root", () -> new BigDecimal("2").sqrt(MathContext.UNLIMITED));
        fails("nan", () -> new BigDecimal(Double.NaN));
        System.out.println(new BigDecimal("42.000").intValueExact() + " " + new BigDecimal("9223372036854775807").longValueExact());
    }
}
