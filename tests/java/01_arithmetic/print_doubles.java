// style: class
// How double and float turn into text: the shortest digits that read back as the same number,
// with an exponent below 10^-3 and from 10^7 on.
public class PrintDoubles {
    public static void main(String[] args) {
        double[] ordinary = {
            0.0, -0.0, 1.0, -1.0, 2.0, 10.0, 100.0, 0.5, 0.25, 0.1, 0.2, 0.3, 0.7, 1.1, 2.2, 3.3, 1.5, 12.5, 99.99,
            3.14159, 2.718281828459045, 1234.5678, 123456.789, 1000000.0, 0.01, 0.05, 0.015, 0.001, 0.00123,
            100.0 / 3, 2.0 / 3, 1.0 / 7, 10.0 / 9, 1e2, 4.35, 4.35 * 100, 1.1 + 2.2, 0.1 * 3, 1.0 - 0.9, 5e-3
        };
        for (double d : ordinary) System.out.println(d);

        System.out.println("-- around the limits of plain notation");
        double[] limits = {
            0.001, 0.0009999, 0.00099999999, 9.999e-4, 1.0e-3, 1.0e-4, 0.00012345, 9999999.0, 9999999.999, 1.0e7, 10000001.0,
            12345678.9, 123456789.0, 1.0e8, 1234567890123.0, 1.0e10, 1.0e15, 1.0e16, 1.2345678901234567e16, 1.0e17
        };
        for (double d : limits) System.out.println(d + " " + -d);

        System.out.println("-- very large and very small");
        double[] extremes = {
            1e20, 1e21, 1e22, 1e23, 2e23, 9e99, 1e100, 1e-10, 1e-5, 1.5e-7, 1e-300, 1.7976931348623157e308,
            4.9e-324, 1e-323, 2e-323, 2.2250738585072014e-308, 2.225073858507201e-308, 6.02214076e23, 1.602176634e-19,
            Double.NaN, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, Double.MIN_VALUE, Double.MAX_VALUE,
            Double.MIN_NORMAL, 9007199254740992.0, 9007199254740993.0, 4503599627370497.5, 9.223372036854775807e18, 5e-324
        };
        for (double d : extremes) System.out.println(d);

        System.out.println("-- powers of ten");
        double p = 1e-6;
        for (int i = 0; i < 16; i++) {
            System.out.print(p + " ");
            p *= 10;
        }
        System.out.println();
        System.out.println("-- powers of two");
        p = 1;
        for (int i = 0; i < 12; i++) {
            System.out.print(p + " ");
            p /= 2;
        }
        System.out.println();
        p = 1;
        for (int i = 0; i < 7; i++) {
            System.out.print(p + " ");
            p *= 1024;
        }
        System.out.println();

        System.out.println("-- float");
        float[] floats = {
            0f, -0f, 1f, 0.1f, 0.2f, 0.3f, 0.5f, 1.1f, 3.3f, 2.5f, 3.14159274f, 100f, 123.456f, 1f / 3, 2f / 3, 10f / 3,
            0.1f + 0.2f, 0.7f * 3, 0.001f, 0.0009f, 1e-5f, 1234567f, 9999999f, 1e7f, 1.0e10f, 16777216f, 16777217f,
            33554432f, 1e20f, 3.4028235e38f, 1.4e-45f, 3e-45f, 1.17549435e-38f, 8.5e9f, 2147483647f, 0.99999994f,
            Float.NaN, Float.POSITIVE_INFINITY, Float.NEGATIVE_INFINITY, Float.MIN_VALUE, Float.MAX_VALUE
        };
        for (float f : floats) System.out.println(f);

        System.out.println("-- the same number as float and as double");
        for (float f : new float[] {0.1f, 1.1f, 0.3f, 100.01f, 1e10f, 1e-10f}) System.out.println(f + " " + (double) f);

        System.out.println("-- other ways to the same text");
        System.out.println(Double.toString(1e-5) + " " + String.valueOf(2.50) + " " + Float.toString(1e9f));
        StringBuilder sb = new StringBuilder();
        sb.append(1.0).append(' ').append(0.1f).append(' ').append(1e7).append(' ').append(-0.0);
        System.out.println(sb);
        Double boxed = 3.0;
        Object object = 2.50f;
        System.out.println(boxed + " " + object + " " + boxed.toString());
        System.out.println((Object) 1e100);
    }
}
