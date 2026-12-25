// style: class
import java.util.*;

public class JavaUtilRandom {
    // The rules of java.util.Random written out, to compare with the real one
    static class Copy {
        private long seed;
        private double spare;
        private boolean hasSpare = false;

        Copy(long seed) { this.seed = (seed ^ 0x5DEECE66DL) & (1L << 48) - 1; }

        private int next(int bits) {
            seed = seed * 0x5DEECE66DL + 0xBL & (1L << 48) - 1;
            return (int) (seed >>> 48 - bits);
        }

        int nextInt() { return next(32); }

        int nextInt(int bound) {
            int r = next(31);
            int m = bound - 1;
            if ((bound & m) == 0) return (int) (bound * (long) r >> 31);
            for (int u = r; u - (r = u % bound) + m < 0; u = next(31)) { }
            return r;
        }

        long nextLong() { return ((long) next(32) << 32) + next(32); }

        boolean nextBoolean() { return next(1) != 0; }

        double nextDouble() { return (((long) next(26) << 27) + next(27)) * 0x1.0p-53; }

        float nextFloat() { return next(24) / (float) (1 << 24); }

        double nextGaussian() {
            if (hasSpare) {
                hasSpare = false;
                return spare;
            }
            double a, b, s;
            do {
                a = 2 * nextDouble() - 1;
                b = 2 * nextDouble() - 1;
                s = a * a + b * b;
            } while (s >= 1 || s == 0);
            double factor = Math.sqrt(-2 * Math.log(s) / s);
            spare = b * factor;
            hasSpare = true;
            return a * factor;
        }
    }

    static double rounded(double x) { return Math.rint(x * 1e9) / 1e9; }

    public static void main(String[] args) {
        Random r = new Random(42);
        System.out.println("nextInt " + r.nextInt() + " " + r.nextInt() + " " + r.nextInt());
        System.out.println("bounds " + r.nextInt(10) + " " + r.nextInt(100) + " " + r.nextInt(16) + " " + r.nextInt(1) + " "
            + r.nextInt(1_000_000_007) + " " + r.nextInt(Integer.MAX_VALUE));
        System.out.println("nextLong " + r.nextLong() + " " + r.nextLong());
        System.out.println("nextDouble " + r.nextDouble() + " " + r.nextDouble());
        System.out.println("nextFloat " + r.nextFloat() + " " + r.nextFloat());
        System.out.println("nextBoolean " + r.nextBoolean() + " " + r.nextBoolean() + " " + r.nextBoolean() + " "
            + r.nextBoolean());
        System.out.println("nextGaussian " + rounded(r.nextGaussian()) + " " + rounded(r.nextGaussian()) + " "
            + rounded(r.nextGaussian()));
        byte[] bytes = new byte[6];
        r.nextBytes(bytes);
        System.out.println("nextBytes " + Arrays.toString(bytes));

        for (long seed : new long[] {0, 1, -1, 12345, Long.MAX_VALUE, Long.MIN_VALUE}) {
            Random s = new Random(seed);
            System.out.println("seed " + seed + ": " + s.nextInt() + " " + s.nextInt(1000) + " " + s.nextLong() + " "
                + s.nextDouble());
        }
        r.setSeed(7);
        int again = r.nextInt();
        r.setSeed(7);
        System.out.println("setSeed " + (again == r.nextInt()) + " " + (new Random(7).nextInt() == again));

        // Small bounds, powers of two and bounds for which some numbers must be thrown away
        int[] bounds = {1, 2, 3, 6, 10, 64, 1000, 1 << 30, (1 << 30) + 1, Integer.MAX_VALUE};
        int wrong = 0;
        long check = 0;
        for (int seed = 0; seed < 50; seed++) {
            Random real = new Random(seed);
            Copy copy = new Copy(seed);
            for (int bound : bounds) {
                int x = real.nextInt(bound);
                if (x != copy.nextInt(bound)) wrong++;
                check = check * 31 + x;
            }
            if (real.nextInt() != copy.nextInt() || real.nextLong() != copy.nextLong()) wrong++;
            if (real.nextBoolean() != copy.nextBoolean() || real.nextFloat() != copy.nextFloat()) wrong++;
            double d = real.nextDouble();
            if (d != copy.nextDouble() || d < 0 || d >= 1) wrong++;
            for (int i = 0; i < 3; i++) if (Math.abs(real.nextGaussian() - copy.nextGaussian()) > 1e-12) wrong++;
        }
        System.out.println("wrong " + wrong + ", check " + check);

        Random dice = new Random(2024);
        int[] counts = new int[11];
        for (int i = 0; i < 36_000; i++) counts[dice.nextInt(6) + dice.nextInt(6)]++;
        System.out.println(Arrays.toString(counts));

        Random g = new Random(99);
        int within = 0;
        double sum = 0;
        for (int i = 0; i < 10_000; i++) {
            double x = g.nextGaussian();
            sum += x;
            if (Math.abs(x) < 1) within++;
        }
        System.out.printf("gaussian: mean %.6f, within one step %d%n", sum / 10_000, within);

        List<String> names = new ArrayList<>(List.of("ann", "bob", "cid", "dan", "eve", "fay"));
        Collections.shuffle(names, new Random(5));
        System.out.println(names);
        StringBuilder password = new StringBuilder();
        String letters = "abcdefghjkmnpqrstuvwxyz23456789";
        Random p = new Random(31337);
        for (int i = 0; i < 16; i++) password.append(letters.charAt(p.nextInt(letters.length())));
        System.out.println(password);

        int walk = 0;
        int farthest = 0;
        Random steps = new Random(8);
        for (int i = 0; i < 1000; i++) {
            walk += steps.nextBoolean() ? 1 : -1;
            farthest = Math.max(farthest, Math.abs(walk));
        }
        System.out.println("walk " + walk + " " + farthest);
        try {
            r.nextInt(0);
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
    }
}
