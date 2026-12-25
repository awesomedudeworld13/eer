// style: class
import java.util.Arrays;

public class BigNumbers {
    // Whole numbers of any size, stored in groups of nine digits, the lowest group first.
    static final class Big implements Comparable<Big> {
        private static final int BASE = 1_000_000_000;
        static final Big ZERO = new Big(new int[0], false);
        static final Big ONE = of(1);

        private final int[] groups;
        private final boolean negative;

        private Big(int[] groups, boolean negative) {
            int length = groups.length;
            while (length > 0 && groups[length - 1] == 0) length--;
            this.groups = length == groups.length ? groups : Arrays.copyOf(groups, length);
            this.negative = negative && length > 0;
        }

        static Big of(long n) {
            int[] groups = new int[3];
            long left = n;
            for (int i = 0; i < 3; i++) {
                groups[i] = (int) Math.abs(left % BASE);
                left /= BASE;
            }
            return new Big(groups, n < 0);
        }

        static Big parse(String s) {
            boolean negative = s.startsWith("-");
            String digits = negative ? s.substring(1) : s;
            if (digits.isEmpty()) throw new NumberFormatException("no digits in '" + s + "'");
            int[] groups = new int[(digits.length() + 8) / 9];
            for (int i = 0; i < groups.length; i++) {
                int end = digits.length() - 9 * i;
                groups[i] = Integer.parseInt(digits.substring(Math.max(0, end - 9), end));
            }
            return new Big(groups, negative);
        }

        private static int compare(int[] a, int[] b) {
            if (a.length != b.length) return a.length < b.length ? -1 : 1;
            for (int i = a.length - 1; i >= 0; i--) if (a[i] != b[i]) return a[i] < b[i] ? -1 : 1;
            return 0;
        }

        private static int[] add(int[] a, int[] b) {
            int[] sum = new int[Math.max(a.length, b.length) + 1];
            int carry = 0;
            for (int i = 0; i < sum.length; i++) {
                int s = carry + (i < a.length ? a[i] : 0) + (i < b.length ? b[i] : 0);
                carry = s >= BASE ? 1 : 0;
                sum[i] = s - carry * BASE;
            }
            return sum;
        }

        // a must not be smaller than b.
        private static int[] subtract(int[] a, int[] b) {
            int[] result = a.clone();
            int borrow = 0;
            for (int i = 0; i < a.length; i++) {
                int d = a[i] - borrow - (i < b.length ? b[i] : 0);
                borrow = d < 0 ? 1 : 0;
                result[i] = d + borrow * BASE;
            }
            return result;
        }

        Big negate() { return new Big(groups, !negative); }

        Big plus(Big o) {
            if (negative == o.negative) return new Big(add(groups, o.groups), negative);
            return compare(groups, o.groups) >= 0 ? new Big(subtract(groups, o.groups), negative)
                : new Big(subtract(o.groups, groups), o.negative);
        }

        Big minus(Big o) { return plus(o.negate()); }

        Big times(Big o) {
            int[] product = new int[groups.length + o.groups.length + 1];
            for (int i = 0; i < groups.length; i++) {
                long carry = 0;
                for (int j = 0; j < o.groups.length || carry > 0; j++) {
                    long cell = product[i + j] + carry + (j < o.groups.length ? (long) groups[i] * o.groups[j] : 0);
                    product[i + j] = (int) (cell % BASE);
                    carry = cell / BASE;
                }
            }
            return new Big(product, negative != o.negative);
        }

        // The quotient and the rest of a division by a small number
        Big[] divide(int by) {
            int[] result = new int[groups.length];
            long rest = 0;
            for (int i = groups.length - 1; i >= 0; i--) {
                long current = rest * BASE + groups[i];
                result[i] = (int) (current / by);
                rest = current % by;
            }
            return new Big[] {new Big(result, negative), of(negative ? -rest : rest)};
        }

        Big power(int n) {
            Big result = ONE;
            for (Big base = this; n > 0; n >>= 1, base = base.times(base)) if ((n & 1) == 1) result = result.times(base);
            return result;
        }

        @Override
        public int compareTo(Big o) {
            if (negative != o.negative) return negative ? -1 : 1;
            return negative ? compare(o.groups, groups) : compare(groups, o.groups);
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Big b && negative == b.negative && Arrays.equals(groups, b.groups);
        }

        @Override
        public int hashCode() { return Arrays.hashCode(groups) * (negative ? -1 : 1); }

        @Override
        public String toString() {
            if (groups.length == 0) return "0";
            StringBuilder sb = new StringBuilder(negative ? "-" : "").append(groups[groups.length - 1]);
            for (int i = groups.length - 2; i >= 0; i--) {
                String part = Integer.toString(groups[i]);
                sb.append("0".repeat(9 - part.length())).append(part);
            }
            return sb.toString();
        }
    }

    static int digitSum(Big b) {
        int sum = 0;
        for (char c : b.toString().toCharArray()) if (c != '-') sum += c - '0';
        return sum;
    }

    // School addition on texts
    static String addTexts(String a, String b) {
        StringBuilder sb = new StringBuilder();
        for (int i = a.length() - 1, j = b.length() - 1, carry = 0; i >= 0 || j >= 0 || carry > 0; i--, j--) {
            int s = carry + (i >= 0 ? a.charAt(i) - '0' : 0) + (j >= 0 ? b.charAt(j) - '0' : 0);
            sb.append((char) ('0' + s % 10));
            carry = s / 10;
        }
        return sb.reverse().toString();
    }

    public static void main(String[] args) {
        Big factorial = Big.ONE;
        for (int i = 2; i <= 50; i++) factorial = factorial.times(Big.of(i));
        System.out.println("50! = " + factorial + ", digit sum " + digitSum(factorial));
        Big a = Big.ZERO;
        Big b = Big.ONE;
        for (int i = 0; i < 200; i++) {
            Big next = a.plus(b);
            a = b;
            b = next;
        }
        System.out.println("fibonacci 200 = " + a);
        System.out.println("2^200 = " + Big.of(2).power(200) + ", 7^0 = " + Big.of(7).power(0));
        System.out.println("(-3)^33 = " + Big.of(-3).power(33));

        Big x = Big.parse("123456789012345678901234567890");
        Big y = Big.parse("-987654321098765432109876543210");
        System.out.println(x.plus(y) + " " + x.minus(y));
        System.out.println(x.times(y));
        System.out.println(y.plus(y.negate()) + " " + x.minus(x).equals(Big.ZERO) + " " + Big.parse("-0") + " "
            + Big.parse("000012"));
        System.out.println(x.compareTo(y) + " " + y.compareTo(x) + " " + x.compareTo(x) + " " + y.compareTo(y.minus(Big.ONE)));
        System.out.println(Big.of(Long.MAX_VALUE) + " " + Big.of(Long.MIN_VALUE) + " " + Big.of(Long.MAX_VALUE).plus(Big.ONE));
        System.out.println(Big.parse("1000000000000000000").minus(Big.ONE) + " " + Big.of(999_999_999).plus(Big.ONE));

        Big[] parts = y.divide(97);
        System.out.println(parts[0] + " rest " + parts[1] + " " + parts[0].times(Big.of(97)).plus(parts[1]).equals(y));
        int twos = 0;
        for (Big n = factorial; ; twos++) {
            Big[] d = n.divide(2);
            if (!d[1].equals(Big.ZERO)) break;
            n = d[0];
        }
        System.out.println("50! can be halved " + twos + " times");
        System.out.println(x.equals(Big.parse("123456789012345678901234567890")) + " "
            + (x.hashCode() == Big.parse("123456789012345678901234567890").hashCode()));
        for (String bad : new String[] {"", "-", "12a"}) {
            try {
                Big.parse(bad);
            } catch (NumberFormatException e) {
                System.out.println("bad: " + e.getMessage());
            }
        }
        System.out.println(addTexts("999", "1") + " " + addTexts("123456789123456789", "987654321") + " " + addTexts("0", "0"));
    }
}
