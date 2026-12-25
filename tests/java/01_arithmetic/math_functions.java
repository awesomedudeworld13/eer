// style: top-level
// The Math class. Results that depend on the last digit of a library function are rounded.

void rounding(double x) {
    System.out.println(x + ": floor " + Math.floor(x) + ", ceil " + Math.ceil(x) + ", round " + Math.round(x)
        + ", rint " + Math.rint(x) + ", int " + (int) x);
}

void approx(String name, double x) {
    System.out.printf("%s = %.9f%n", name, x);
}

void main() {
    double[] values = {
        2.4, 2.5, 2.6, 3.5, -2.4, -2.5, -2.6, -3.5, 0.5, -0.5, 0.0, -0.0, 0.49999999999999994, 1e15, 1e20, -1e20
    };
    for (double v : values) rounding(v);
    rounding(Double.NaN);
    rounding(Double.POSITIVE_INFINITY);
    System.out.println("round of a float: " + Math.round(2.5f) + " " + Math.round(-2.5f) + " " + Math.round(1e10f));
    double cents = 12.3456;
    System.out.println("two decimals: " + Math.round(cents * 100) / 100.0 + ", with int: " + Math.round(cents * 100) / 100);

    System.out.println("abs " + Math.abs(-5) + " " + Math.abs(-5.5) + " " + Math.abs(-0.0) + " " + Math.abs(-7L)
        + " " + Math.abs(-1.5f));
    System.out.println("max " + Math.max(3, 9) + " " + Math.max(3, 9.5) + " " + Math.max(3L, 9) + " " + Math.max(-0.0, 0.0));
    System.out.println("min " + Math.min(3, 9) + " " + Math.min(-0.0, 0.0) + " " + Math.min(Double.NaN, 1)
        + " " + Math.min('a', 'b'));
    System.out.println("nested " + Math.max(Math.max(1, 7), Math.min(9, 8)));
    System.out.println("signum " + Math.signum(-3.2) + " " + Math.signum(0.0) + " " + Math.signum(8.0));
    System.out.println("Integer.signum " + Integer.signum(-9) + " " + Integer.signum(0) + " " + Integer.signum(4));

    System.out.println("sqrt " + Math.sqrt(16) + " " + Math.sqrt(2) + " " + Math.sqrt(-1) + " " + Math.sqrt(0.25)
        + " " + Math.sqrt(1e10));
    System.out.println("pow " + Math.pow(2, 10) + " " + Math.pow(2, -1) + " " + Math.pow(-2, 3) + " " + Math.pow(0, 0)
        + " " + Math.pow(9, 0.5));
    System.out.println("pow " + Math.pow(-8, 1.0 / 3) + " " + Math.pow(10, 3) + " " + Math.pow(2, 62)
        + " " + Math.pow(10, 400));
    System.out.println("(int) pow " + (int) Math.pow(3, 4) + " " + (int) Math.pow(10, 10) + " " + (long) Math.pow(10, 10));
    System.out.println("hypot " + Math.hypot(3, 4) + ", cbrt " + Math.cbrt(27) + " " + Math.cbrt(-8));
    System.out.println("PI " + Math.PI + ", E " + Math.E);
    System.out.println("sin(0) " + Math.sin(0) + ", cos(0) " + Math.cos(0) + ", exp(0) " + Math.exp(0)
        + ", log(1) " + Math.log(1));
    System.out.println("log(0) " + Math.log(0) + ", log(-1) " + Math.log(-1) + ", log10(1000) " + Math.log10(1000));

    approx("sin(1)", Math.sin(1));
    approx("cos(1)", Math.cos(1));
    approx("tan(1)", Math.tan(1));
    approx("asin(0.5)", Math.asin(0.5));
    approx("acos(0.5)", Math.acos(0.5));
    approx("atan(1)", Math.atan(1));
    approx("atan2(-1, -1)", Math.atan2(-1, -1));
    approx("sinh(1)", Math.sinh(1));
    approx("cosh(1)", Math.cosh(1));
    approx("tanh(0.5)", Math.tanh(0.5));
    approx("exp(2)", Math.exp(2));
    approx("log(10)", Math.log(10));
    approx("log10(2)", Math.log10(2));
    approx("log1p(0.001)", Math.log1p(0.001));
    approx("expm1(0.001)", Math.expm1(0.001));
    approx("pow(1.1, 10)", Math.pow(1.1, 10));
    approx("cbrt(2)", Math.cbrt(2));
    approx("toRadians(180)", Math.toRadians(180));
    approx("toDegrees(PI / 6)", Math.toDegrees(Math.PI / 6));
    approx("hypot(1, 1)", Math.hypot(1, 1));

    System.out.println("floorDiv " + Math.floorDiv(-7, 2) + ", floorMod " + Math.floorMod(-7, 2));
    System.out.println("addExact " + Math.addExact(2, 3) + ", multiplyExact " + Math.multiplyExact(1000000L, 1000000L));
    System.out.println("negateExact " + Math.negateExact(5) + ", toIntExact " + Math.toIntExact(123L));
    try {
        Math.addExact(Integer.MAX_VALUE, 1);
    } catch (ArithmeticException e) {
        System.out.println("addExact failed: " + e.getMessage());
    }
    try {
        Math.multiplyExact(Long.MAX_VALUE, 2L);
    } catch (ArithmeticException e) {
        System.out.println("multiplyExact failed: " + e.getMessage());
    }
    try {
        Math.toIntExact(1L << 40);
    } catch (ArithmeticException e) {
        System.out.println("toIntExact failed: " + e.getMessage());
    }

    System.out.println("clamp " + Math.clamp(15, 0, 10) + " " + Math.clamp(-3.5, -1.0, 1.0));
    System.out.println("ceilDiv " + Math.ceilDiv(7, 2) + " " + Math.ceilDiv(-7, 2));
}
