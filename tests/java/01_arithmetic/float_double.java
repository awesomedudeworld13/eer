// style: class
// float and double arithmetic, rounded after every operation as IEEE 754 asks.
public class FloatDouble {
    static double multiplyAdd(double a, double b, double c) {
        return a * b + c;
    }

    static String compare(double a, double b) {
        return (a < b) + " " + (a <= b) + " " + (a == b) + " " + (a != b) + " " + (a >= b) + " " + (a > b);
    }

    public static void main(String[] args) {
        System.out.println("0.1 + 0.2 = " + (0.1 + 0.2));
        System.out.println("0.1f + 0.2f = " + (0.1f + 0.2f));
        System.out.println("0.1f + 0.2 = " + (0.1f + 0.2));
        System.out.println("0.1 + 0.2 == 0.3: " + (0.1 + 0.2 == 0.3));
        System.out.println("0.1f == 0.1: " + (0.1f == 0.1));
        System.out.println("0.5f == 0.5: " + (0.5f == 0.5));
        System.out.println("(double) 0.1f = " + (double) 0.1f);
        System.out.println("(float) 0.1 = " + (float) 0.1);
        System.out.println("1f / 3 = " + 1f / 3);
        System.out.println("1.0 / 3 = " + 1.0 / 3);
        System.out.println("(float) (1.0 / 3) = " + (float) (1.0 / 3));

        float sum = 0;
        double dsum = 0;
        for (int i = 0; i < 1000; i++) {
            sum += 0.1f;
            dsum += 0.1;
        }
        System.out.println("float sum " + sum + ", double sum " + dsum);

        // Whole numbers stop being exact at 2^24 in float and at 2^53 in double.
        float f = 16777216f;
        System.out.println("float 2^24 + 1 = " + (f + 1) + ", equal: " + (f + 1 == f));
        double d = 9007199254740992.0;
        System.out.println("double 2^53 + 1 = " + (d + 1) + ", equal: " + (d + 1 == d));
        System.out.println("double 2^53 + 2 = " + (d + 2));
        int big = 16777217;
        System.out.println("int to float and back: " + (int) (float) big + ", equal: " + (big == (float) big));
        System.out.println("int + float: " + (big + 0f) + ", int + double: " + (big + 0.0));

        double nan = 0.0 / 0.0;
        double inf = 1.0 / 0.0;
        System.out.println("nan " + nan + ", inf " + inf + ", -inf " + -inf);
        System.out.println("inf - inf = " + (inf - inf) + ", inf * 0 = " + inf * 0 + ", inf + 1 = " + (inf + 1));
        System.out.println("1 / inf = " + 1 / inf + ", -1 / inf = " + -1 / inf);
        System.out.println("nan with nan: " + compare(nan, nan));
        System.out.println("nan with 1: " + compare(nan, 1));
        System.out.println("inf with inf: " + compare(inf, inf));
        System.out.println("0.0 with -0.0: " + compare(0.0, -0.0));
        System.out.println("1 with 2: " + compare(1, 2));
        System.out.println("!(nan < 1): " + !(nan < 1) + ", nan >= 1: " + (nan >= 1));
        System.out.println("isNaN " + Double.isNaN(nan) + " " + Double.isNaN(1) + ", isInfinite " + Double.isInfinite(-inf));
        System.out.println("compare(nan, inf) = " + Double.compare(nan, inf));
        System.out.println("compare(0.0, -0.0) = " + Double.compare(0.0, -0.0));
        System.out.println("compare(1.5, 2.5) = " + Double.compare(1.5, 2.5));
        System.out.println("1 / -0.0 = " + 1 / -0.0);
        System.out.println("0.0 - 0.0 = " + (0.0 - 0.0) + ", -0.0 - 0.0 = " + (-0.0 - 0.0) + ", -0.0 + 0.0 = " + (-0.0 + 0.0));
        double zero = 0;
        System.out.println("-zero = " + -zero + ", 0 - zero = " + (0 - zero) + ", zero * -1 = " + zero * -1);

        System.out.println("overflow " + Double.MAX_VALUE * 2 + " " + Float.MAX_VALUE * 2 + " " + (double) Float.MAX_VALUE * 2);
        System.out.println("underflow " + Double.MIN_VALUE / 2 + " " + -Double.MIN_VALUE / 2);
        System.out.println("double max to float " + (float) Double.MAX_VALUE);
        System.out.println("small to float " + (float) 1e-50);

        // A fused multiply-add would keep the lost digits and give another answer.
        double a = 1 + 1.0 / 134217728;
        double product = a * a;
        System.out.println("a * a - product = " + multiplyAdd(a, a, -product));
        double third = 1.0 / 3;
        System.out.println("third * 3 - 1 = " + multiplyAdd(third, 3, -1));

        // Float operations stay in float.
        float x = 16777216f;
        float y = 1f;
        System.out.println("(x + y) + y = " + ((x + y) + y) + ", x + (y + y) = " + (x + (y + y)));
        float big1 = 1e38f;
        System.out.println("big * 10 / 10 = " + big1 * 10 / 10 + ", in double = " + (double) big1 * 10 / 10);
        double e20 = 1e20;
        System.out.println("(1e20 + 1) - 1e20 = " + ((e20 + 1) - e20) + ", 1 + (1e20 - 1e20) = " + (1 + (e20 - e20)));

        double u = 0.7;
        u++;
        System.out.println("0.7++ = " + u);
        float v = 2.5f;
        v--;
        System.out.println("2.5f-- = " + v);
        int counted = 0;
        for (double t = 0; t < 1; t += 0.1) counted++;
        System.out.println("steps of 0.1 below 1: " + counted);
        counted = 0;
        for (float t = 0; t < 1; t += 0.1f) counted++;
        System.out.println("steps of 0.1f below 1: " + counted);

        double guess = 1;
        for (int i = 0; i < 6; i++) {
            guess = (guess + 2 / guess) / 2;
            System.out.println("sqrt(2) ~ " + guess);
        }
        System.out.println("sqrt(2) = " + Math.sqrt(2));
        double celsius = 36.6;
        System.out.println("fahrenheit " + (celsius * 9 / 5 + 32) + " or " + (9 / 5 * celsius + 32));
    }
}
