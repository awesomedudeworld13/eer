// style: top-level
// Integer division rounds towards zero, and % takes the sign of the left operand.

void divide(int a, int b) {
    System.out.println(a + " / " + b + " = " + a / b + "   " + a + " % " + b + " = " + a % b);
}

void divideLong(long a, long b) {
    System.out.println(a + "L / " + b + " = " + a / b + "   % = " + a % b);
}

void floor(int a, int b) {
    System.out.println("floorDiv(" + a + ", " + b + ") = " + Math.floorDiv(a, b)
        + "   floorMod = " + Math.floorMod(a, b));
}

void divideDouble(double a, double b) {
    System.out.println(a + " / " + b + " = " + a / b + "   % = " + a % b);
}

boolean isOdd(int n) {
    return n % 2 != 0;
}

boolean wrongIsOdd(int n) {
    return n % 2 == 1;
}

void main() {
    divide(7, 2);
    divide(-7, 2);
    divide(7, -2);
    divide(-7, -2);
    divide(6, 3);
    divide(-6, 3);
    divide(1, 3);
    divide(-1, 3);
    divide(0, 5);
    divide(0, -5);
    divide(2147483647, -1);
    divide(2147483647, 10);
    divide(-2147483648, 10);
    divide(-2147483648, 2);
    // The true result does not fit; it must wrap instead of crashing.
    divide(-2147483648, -1);
    divide(5, -2147483648);
    divide(-2147483648, -2147483648);

    divideLong(10000000000L, 3);
    divideLong(-10000000000L, 3);
    divideLong(Long.MIN_VALUE, -1);
    divideLong(Long.MIN_VALUE, 10);
    divideLong(Long.MAX_VALUE, 1000);
    divideLong(5, -10000000000L);

    floor(7, 3);
    floor(-7, 3);
    floor(7, -3);
    floor(-7, -3);
    floor(-6, 3);
    floor(-1, 5);
    floor(-2147483648, -1);
    System.out.println("floorMod(-13L, 5) = " + Math.floorMod(-13L, 5));
    System.out.println("floorDiv(-13L, 5L) = " + Math.floorDiv(-13L, 5L));

    for (int n = -3; n <= 3; n++) {
        System.out.println(n + " is odd: " + isOdd(n) + ", with == 1: " + wrongIsOdd(n));
    }

    // Mixed operands: the division is done in the wider type.
    System.out.println("7 / 2 * 2.0 = " + 7 / 2 * 2.0);
    System.out.println("7 / 2.0 * 2 = " + 7 / 2.0 * 2);
    System.out.println("2.0 * 7 / 2 = " + 2.0 * 7 / 2);
    System.out.println("1 / 2 = " + 1 / 2);
    System.out.println("1 / 2.0 = " + 1 / 2.0);
    System.out.println("1 / 2f = " + 1 / 2f);
    System.out.println("(double) (1 / 2) = " + (double) (1 / 2));
    System.out.println("(double) 1 / 2 = " + (double) 1 / 2);
    System.out.println("'a' / 2 = " + 'a' / 2);
    System.out.println("'a' % 10 = " + 'a' % 10);
    int percent = 3 / 4 * 100;
    System.out.println("3 / 4 * 100 = " + percent);
    System.out.println("3 * 100 / 4 = " + 3 * 100 / 4);

    divideDouble(5.5, 2);
    divideDouble(-5.5, 2);
    divideDouble(5.5, -2);
    divideDouble(-5.5, -2);
    divideDouble(1, 3);
    divideDouble(1e18, 7);
    divideDouble(1, 0);
    divideDouble(-1, 0);
    divideDouble(0, 0);
    divideDouble(-0.0, 5);
    divideDouble(-4, 2);
    divideDouble(3, Double.POSITIVE_INFINITY);
    divideDouble(Double.POSITIVE_INFINITY, 3);
    float f = 10f % 3.3f;
    System.out.println("10f % 3.3f = " + f);
    double tenths = 1.0 % 0.1;
    System.out.println("1.0 % 0.1 = " + tenths);

    int digits = 0;
    int sum = 0;
    for (int n = 9081726; n > 0; n /= 10) {
        digits++;
        sum += n % 10;
    }
    System.out.println("digits " + digits + ", sum " + sum);
    int reversed = 0;
    for (int n = -12345; n != 0; n /= 10) reversed = reversed * 10 + n % 10;
    System.out.println("reversed -12345 = " + reversed);

    int hours = 100000 / 3600;
    int minutes = 100000 % 3600 / 60;
    int seconds = 100000 % 60;
    System.out.println(hours + ":" + minutes + ":" + seconds);
}
