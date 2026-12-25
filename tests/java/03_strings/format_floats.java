// style: class
// Fractions in String.format. Java rounds the shortest decimal form of the number half up,
// while C rounds the exact binary value, so the two differ on many ordinary inputs.
public class FormatFloats {
    static void show(String format, double... values) {
        StringBuilder line = new StringBuilder(format);
        for (double v : values) line.append(" [").append(String.format(format, v)).append(']');
        System.out.println(line);
    }

    public static void main(String[] args) {
        double[] values = {0, 1, -1, 3.14159265, 2.71828, 1234.5678, -0.5, 1e-5, 99.999, 1e6, 123456789.987654321};
        for (String format : new String[] {"%f", "%.3f", "%.1f", "%.0f", "%8.2f", "%-8.2f", "%08.2f", "%+.2f", "%,.2f"}) {
            show(format, values);
        }
        show("%e", values);
        show("%.2e", values);
        show("%.0e", values);
        show("%E", values);
        show("%12.3e", values);

        System.out.println("-- halves round up, away from zero");
        show("%.0f", 0.5, 1.5, 2.5, 3.5, 4.5, -0.5, -1.5, -2.5);
        show("%.1f", 0.05, 0.15, 0.25, 0.35, 0.45, 0.75, 0.95, 9.95, -0.25);
        show("%.2f", 0.125, 0.375, 0.005, 0.015, 0.025, 0.045, 1.005, 1.115, 2.675, 1.255, 4.35, 1.045, 10.235);
        show("%.3f", 0.0005, 0.0015, 1.0005, 2.0005, 1.2345, 3.14159);
        show("%.1f", 0.04, 0.049, 0.05, 0.0499999, 0.96, 0.949);
        show("%.2e", 1.125, 1.255, 12550.0, 0.0012345);

        System.out.println("-- more digits than the number has");
        show("%.20f", 0.1, 0.5, 1.0 / 3, 1e-10, 2.0 / 3);
        show("%.15f", 0.1, 0.2, 0.1 + 0.2, 100.0 / 3);
        show("%.17f", 0.1, 0.3);
        show("%.10f", 0.1f, 1e10f);
        show("%.2f", 1e15 / 7, 1e20, 1e22 / 7, 1.0E23);
        show("%f", 1e-7, 4.9e-7, 5e-7, 5.1e-7, Double.MIN_VALUE);

        System.out.println("-- special values");
        show("%f", Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY);
        show("%8.2f", Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY);
        show("%-10.1f", Double.NaN, Double.NEGATIVE_INFINITY);
        show("%.1f", -0.0, -0.04, 0.04, -0.06);
        show("%e", 0.0, -0.0, 1e100, 1e-100, Double.MAX_VALUE, Double.MIN_VALUE, Double.NaN);
        show("%.0f", 1e15, 123456789012345678.0, 9007199254740993.0, 0.49999999999999994);

        System.out.println("-- in use");
        System.out.println(String.format("%.2f %.2f", 1.5f, 2.25f));
        Double boxed = 2.5;
        System.out.println(String.format("%.2f|%6.1f|%s", boxed, boxed, boxed));
        System.out.println(String.format("total: %,.2f EUR", 1234567.891));
        System.out.println(String.format("%.1f%%", 12.34));
        System.out.println(String.format("%5.1f|%5.1f|%5.1f", 1.25, 22.35, 333.45));
        double sum = 0;
        for (int i = 1; i <= 5; i++) {
            sum += i / 3.0;
            System.out.printf("%d %.4f %10.4f%n", i, i / 3.0, sum);
        }
        System.out.printf("average %.2f, scientific %.3e%n", sum / 5, sum * 1e9);
    }
}
