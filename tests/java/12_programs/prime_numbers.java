// style: top-level
import java.util.*;

boolean[] sieve(int limit) {
    boolean[] composite = new boolean[limit + 1];
    composite[0] = composite[1] = true;
    for (int p = 2; (long) p * p <= limit; p++) {
        if (composite[p]) continue;
        for (int m = p * p; m <= limit; m += p) composite[m] = true;
    }
    return composite;
}

// Remembers the smallest prime factor of every number
int[] smallestFactors(int limit) {
    int[] factor = new int[limit + 1];
    List<Integer> primes = new ArrayList<>();
    for (int n = 2; n <= limit; n++) {
        if (factor[n] == 0) {
            factor[n] = n;
            primes.add(n);
        }
        for (int p : primes) {
            if (p > factor[n] || (long) p * n > limit) break;
            factor[p * n] = p;
        }
    }
    return factor;
}

// The primes between two large numbers
List<Long> between(long low, long high) {
    int root = (int) Math.sqrt(high) + 1;
    boolean[] small = sieve(root);
    boolean[] composite = new boolean[(int) (high - low + 1)];
    for (int p = 2; p <= root; p++) {
        if (small[p]) continue;
        for (long m = Math.max((long) p * p, (low + p - 1) / p * p); m <= high; m += p) composite[(int) (m - low)] = true;
    }
    List<Long> result = new ArrayList<>();
    for (int i = 0; i < composite.length; i++) if (!composite[i] && low + i > 1) result.add(low + i);
    return result;
}

String factorize(long n) {
    StringBuilder sb = new StringBuilder();
    for (long p = 2; p * p <= n; p++) {
        int power = 0;
        while (n % p == 0) {
            n /= p;
            power++;
        }
        if (power > 0) sb.append(sb.length() > 0 ? " * " : "").append(p).append(power > 1 ? "^" + power : "");
    }
    if (n > 1) sb.append(sb.length() > 0 ? " * " : "").append(n);
    return sb.length() == 0 ? "1" : sb.toString();
}

long gcd(long a, long b) {
    return b == 0 ? Math.abs(a) : gcd(b, a % b);
}

long power(long base, long exponent, long modulus) {
    long result = 1;
    base %= modulus;
    while (exponent > 0) {
        if ((exponent & 1) == 1) result = result * base % modulus;
        base = base * base % modulus;
        exponent >>= 1;
    }
    return result;
}

boolean probablyPrime(long n) {
    if (n < 2) return false;
    int[] witnesses = {2, 3, 5, 7, 11};
    for (int p : witnesses) if (n % p == 0) return n == p;
    long d = n - 1;
    int twos = Long.numberOfTrailingZeros(d);
    d >>= twos;
    outer:
    for (int a : witnesses) {
        long x = power(a, d, n);
        if (x == 1 || x == n - 1) continue;
        for (int i = 1; i < twos; i++) {
            x = x * x % n;
            if (x == n - 1) continue outer;
        }
        return false;
    }
    return true;
}

// Returns x with a * x = 1 (mod m), by the extended algorithm of Euclid.
long inverse(long a, long m) {
    long r0 = m, r1 = a % m, t0 = 0, t1 = 1;
    while (r1 != 0) {
        long q = r0 / r1;
        long r = r0 - q * r1;
        long t = t0 - q * t1;
        r0 = r1;
        r1 = r;
        t0 = t1;
        t1 = t;
    }
    if (r0 != 1) throw new ArithmeticException(a + " has no inverse modulo " + m);
    return t0 < 0 ? t0 + m : t0;
}

void main() {
    boolean[] composite = sieve(1_000_000);
    int count = 0, twins = 0, last = 0, gap = 0;
    long sum = 0;
    for (int n = 2; n < composite.length; n++) {
        if (composite[n]) continue;
        count++;
        sum += n;
        if (n - last == 2) twins++;
        if (last > 0) gap = Math.max(gap, n - last);
        last = n;
    }
    System.out.println(count + " primes, sum " + sum + ", twins " + twins + ", largest " + last + ", widest gap " + gap);

    int[] factor = smallestFactors(100_000);
    boolean same = true;
    int[] kinds = new int[8];
    for (int n = 2; n < factor.length; n++) {
        if ((factor[n] == n) == composite[n]) same = false;
        int distinct = 0;
        for (int m = n; m > 1; ) {
            int p = factor[m];
            distinct++;
            while (m % p == 0) m /= p;
        }
        kinds[distinct]++;
    }
    System.out.println("both sieves agree: " + same + ", numbers by count of prime factors " + Arrays.toString(kinds));

    System.out.println(between(1_000_000_000_000L, 1_000_000_000_150L));
    System.out.println(between(1, 30));
    long[] numbers = {1, 2, 97, 360, 1001, 65536, 999_999_000_001L, 600_851_475_143L};
    for (long n : numbers) System.out.println(n + " = " + factorize(n));
    System.out.println(gcd(1071, 462) + " " + gcd(-12, 18) + " " + gcd(0, 5) + " " + 21L * 6 / gcd(21, 6));

    int wrong = 0;
    for (int n = 0; n < 5000; n++) if (probablyPrime(n) == composite[n]) wrong++;
    System.out.println("wrong " + wrong + ", " + probablyPrime(2147483647) + " " + probablyPrime(2147483645) + " "
        + probablyPrime(561));
    System.out.println(power(2, 100, 1_000_000_007) + " " + power(3, 0, 7) + " " + inverse(3, 11) + " "
        + inverse(123456789, 1_000_000_007) * 123456789 % 1_000_000_007);
    try {
        inverse(6, 9);
    } catch (ArithmeticException e) {
        System.out.println(e.getMessage());
    }

    // Every even number is the sum of two primes: the smallest first part
    StringBuilder goldbach = new StringBuilder();
    for (int n = 4; n <= 100; n += 12) {
        int p = 2;
        while (composite[p] || composite[n - p]) p++;
        goldbach.append(n).append('=').append(p).append('+').append(n - p).append(' ');
    }
    System.out.println(goldbach.toString().trim());
}
