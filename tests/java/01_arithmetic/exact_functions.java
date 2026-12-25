// style: class
/** The functions of Math whose results are the same with every Java: they come from fdlibm. */
public class ExactFunctions {
    static long seed = 4242;

    static double next(double limit) {
        seed = seed * 6364136223846793005L + 1442695040888963407L;
        return ((seed ^ (seed >>> 29)) >> 11) * 0x1p-52 * limit;
    }

    static String all(double x, double y) {
        return Math.cbrt(x) + " " + Math.hypot(x, y) + " " + Math.asin(x) + " " + Math.acos(x) + " " + Math.atan(x)
            + " " + Math.atan2(x, y) + " " + Math.sinh(x) + " " + Math.cosh(x) + " " + Math.tanh(x)
            + " " + Math.expm1(x) + " " + Math.log1p(x) + " " + StrictMath.log(x);
    }

    public static void main(String[] args) {
        double[] special = {
            0.0, -0.0, 1, -1, 0.5, Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.MIN_VALUE,
            Double.MAX_VALUE, 1e-300, 27, 1e20, 710.0, 710.4758600739439, 710.475860073944, 22, 1.1, 3, 1000,
        };
        for (double x : special) System.out.println(x + ": " + all(x, 4));
        for (double x : special) {
            StringBuilder line = new StringBuilder();
            for (double y : special) line.append(Math.hypot(x, y)).append(' ').append(Math.atan2(x, y)).append(' ');
            System.out.println(x + ": " + line.toString().hashCode());
        }
        for (double limit : new double[] {0.001, 1, 5, 50, 800, 1e9}) {
            long sum = 0;
            for (int i = 0; i < 3000; i++) sum = sum * 31 + all(next(limit), next(limit)).hashCode();
            System.out.println(limit + ": " + sum);
        }
        System.out.println(Math.log10(1000) + " " + Math.log10(1e15) + " " + Math.log10(1e-5) + " " + Math.log10(2));
    }
}
