// style: class
import java.util.*;

public class ExactFractions {
    static final class Fraction implements Comparable<Fraction> {
        static final Fraction ZERO = new Fraction(0, 1);
        static final Fraction ONE = new Fraction(1, 1);

        private final long top;
        private final long bottom;

        Fraction(long top, long bottom) {
            if (bottom == 0) throw new ArithmeticException(top + "/0");
            long divisor = gcd(top, bottom);
            if (bottom < 0) divisor = -divisor;
            this.top = top / divisor;
            this.bottom = bottom / divisor;
        }

        static Fraction of(long n) { return new Fraction(n, 1); }

        static Fraction parse(String s) {
            int slash = s.indexOf('/');
            if (slash >= 0) return new Fraction(Long.parseLong(s.substring(0, slash)), Long.parseLong(s.substring(slash + 1)));
            int point = s.indexOf('.');
            if (point < 0) return of(Long.parseLong(s.trim()));
            long bottom = 1;
            for (int i = point + 1; i < s.length(); i++) bottom *= 10;
            return new Fraction(Long.parseLong(s.substring(0, point) + s.substring(point + 1)), bottom);
        }

        static long gcd(long a, long b) {
            while (b != 0) {
                long rest = a % b;
                a = b;
                b = rest;
            }
            return Math.abs(a);
        }

        // The exact methods throw an exception when the result does not fit in a long.
        Fraction plus(Fraction o) {
            long shared = gcd(bottom, o.bottom);
            long left = Math.multiplyExact(top, o.bottom / shared);
            long right = Math.multiplyExact(o.top, bottom / shared);
            return new Fraction(Math.addExact(left, right), Math.multiplyExact(bottom / shared, o.bottom));
        }

        Fraction negate() { return new Fraction(-top, bottom); }

        Fraction minus(Fraction o) { return plus(o.negate()); }

        Fraction times(Fraction o) {
            long a = gcd(top, o.bottom);
            long b = gcd(o.top, bottom);
            return new Fraction(Math.multiplyExact(top / a, o.top / b), Math.multiplyExact(bottom / b, o.bottom / a));
        }

        Fraction over(Fraction o) { return times(new Fraction(o.bottom, o.top)); }

        Fraction power(int n) {
            if (n < 0) return ONE.over(power(-n));
            Fraction result = ONE;
            for (int i = 0; i < n; i++) result = result.times(this);
            return result;
        }

        int sign() { return Long.signum(top); }

        double value() { return (double) top / bottom; }

        @Override
        public int compareTo(Fraction o) { return minus(o).sign(); }

        @Override
        public boolean equals(Object o) { return o instanceof Fraction f && top == f.top && bottom == f.bottom; }

        @Override
        public int hashCode() { return Long.hashCode(top) * 31 + Long.hashCode(bottom); }

        @Override
        public String toString() { return bottom == 1 ? "" + top : top + "/" + bottom; }
    }

    static List<Long> continued(Fraction f) {
        List<Long> parts = new ArrayList<>();
        while (true) {
            long whole = Math.floorDiv(f.top, f.bottom);
            parts.add(whole);
            Fraction rest = f.minus(Fraction.of(whole));
            if (rest.sign() == 0) return parts;
            f = Fraction.ONE.over(rest);
        }
    }

    // The nearest fraction with a small number below the line
    static Fraction near(double x, long largest) {
        long p0 = 0, q0 = 1, p1 = 1, q1 = 0;
        double rest = x;
        while (true) {
            long a = (long) Math.floor(rest);
            if (q0 + a * q1 > largest) return new Fraction(p1, q1);
            long p = p0 + a * p1;
            long q = q0 + a * q1;
            p0 = p1;
            q0 = q1;
            p1 = p;
            q1 = q;
            if (rest == a) return new Fraction(p1, q1);
            rest = 1 / (rest - a);
        }
    }

    // A sum of different fractions with 1 on top
    static String egyptian(Fraction f) {
        StringJoiner parts = new StringJoiner(" + ");
        while (f.sign() > 0) {
            Fraction part = new Fraction(1, (f.bottom + f.top - 1) / f.top);
            parts.add(part.toString());
            f = f.minus(part);
        }
        return parts.toString();
    }

    // Digits after the point, with the part that repeats in brackets
    static String decimal(Fraction f) {
        StringBuilder sb = new StringBuilder().append(f.top / f.bottom);
        long rest = f.top % f.bottom;
        if (rest != 0) sb.append('.');
        Map<Long, Integer> seen = new HashMap<>();
        while (rest != 0) {
            Integer before = seen.put(rest, sb.length());
            if (before != null) return sb.insert(before, "(").append(')').toString();
            sb.append(rest * 10 / f.bottom);
            rest = rest * 10 % f.bottom;
        }
        return sb.toString();
    }

    static Fraction[] solve(Fraction[][] m) {
        int n = m.length;
        for (int c = 0; c < n; c++) {
            int pivot = c;
            while (pivot < n && m[pivot][c].sign() == 0) pivot++;
            if (pivot == n) throw new IllegalArgumentException("no single solution");
            Fraction[] t = m[c];
            m[c] = m[pivot];
            m[pivot] = t;
            for (int r = 0; r < n; r++) {
                if (r == c) continue;
                Fraction factor = m[r][c].over(m[c][c]);
                for (int k = c; k <= n; k++) m[r][k] = m[r][k].minus(factor.times(m[c][k]));
            }
        }
        Fraction[] x = new Fraction[n];
        for (int i = 0; i < n; i++) x[i] = m[i][n].over(m[i][i]);
        return x;
    }

    static Fraction[][] table(int[][] numbers) {
        Fraction[][] m = new Fraction[numbers.length][];
        for (int r = 0; r < m.length; r++) {
            m[r] = new Fraction[numbers[r].length];
            for (int c = 0; c < m[r].length; c++) m[r][c] = Fraction.of(numbers[r][c]);
        }
        return m;
    }

    public static void main(String[] args) {
        Fraction a = new Fraction(3, 4);
        Fraction b = Fraction.parse("-5/6");
        System.out.println(a.plus(b) + " " + a.minus(b) + " " + a.times(b) + " " + a.over(b) + " " + b.power(3) + " "
            + b.power(-2) + " " + b.power(0));
        System.out.println(new Fraction(6, -8) + " " + new Fraction(0, -5) + " " + new Fraction(-10, -5) + " "
            + Fraction.parse("0.125") + " " + Fraction.parse("-2.50") + " " + Fraction.parse(" 7 ") + " " + b.value());
        System.out.println(a.compareTo(b) + " " + b.compareTo(a) + " " + a.equals(new Fraction(75, 100)) + " "
            + (a.hashCode() == new Fraction(-6, -8).hashCode()) + " " + a.equals("3/4") + " " + a.compareTo(a));

        Fraction harmonic = Fraction.ZERO;
        for (int i = 1; i <= 25; i++) harmonic = harmonic.plus(new Fraction(1, i));
        System.out.println("harmonic " + harmonic + " " + harmonic.value());
        System.out.println("continued " + continued(new Fraction(415, 93)) + " " + continued(new Fraction(-7, 3)) + " "
            + continued(a));
        System.out.println("near " + near(Math.PI, 10) + " " + near(Math.PI, 1000) + " " + near(0.75, 100) + " "
            + near(Math.sqrt(2), 100));
        System.out.println("egyptian " + egyptian(new Fraction(7, 15)) + ", " + egyptian(new Fraction(4, 13)) + ", "
            + egyptian(a));
        int[][] pairs = {{1, 7}, {1, 6}, {5, 8}, {4, 2}, {22, 7}, {1, 97}};
        for (int[] p : pairs) System.out.print(decimal(new Fraction(p[0], p[1])) + " ");
        System.out.println();

        System.out.println(Arrays.toString(solve(table(new int[][] {{2, 1, -1, 8}, {-3, -1, 2, -11}, {-2, 1, 2, -3}}))));
        System.out.println(Arrays.toString(solve(table(new int[][] {{0, 3, 1}, {7, 5, 2}}))));
        TreeSet<Fraction> farey = new TreeSet<>();
        for (int bottom = 1; bottom <= 5; bottom++) for (int top = 0; top <= bottom; top++) farey.add(new Fraction(top, bottom));
        System.out.println(farey);

        String[] problems = {"1/0", "1/2/3", "x"};
        for (String p : problems) {
            try {
                System.out.println(Fraction.parse(p));
            } catch (ArithmeticException | NumberFormatException e) {
                System.out.println("[" + p + "] " + e.getMessage());
            }
        }
        try {
            Fraction f = new Fraction(1, 3);
            for (int i = 1; ; i++) {
                f = f.times(f);
                System.out.print(i + " ");
            }
        } catch (ArithmeticException e) {
            System.out.println(e.getMessage());
        }
        try {
            solve(table(new int[][] {{1, 2, 3}, {2, 4, 6}}));
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
