// style: class
// The type of an expression, made visible by an overloaded method.
public class NumericPromotion {
    static String type(byte x) { return "byte " + x; }
    static String type(short x) { return "short " + x; }
    static String type(char x) { return "char " + x; }
    static String type(int x) { return "int " + x; }
    static String type(long x) { return "long " + x; }
    static String type(float x) { return "float " + x; }
    static String type(double x) { return "double " + x; }
    static String type(boolean x) { return "boolean " + x; }
    static String type(String x) { return "String " + x; }

    static void show(String expression, String type) {
        System.out.println(expression + " -> " + type);
    }

    public static void main(String[] args) {
        byte b = 5;
        short s = 6;
        char c = 'c';
        int i = 7;
        long l = 8;
        float f = 9;
        double d = 10;
        boolean yes = true;
        boolean no = false;

        show("b", type(b));
        show("b + b", type(b + b));
        show("b + s", type(b + s));
        show("c + c", type(c + c));
        show("c + 1", type(c + 1));
        show("-b", type(-b));
        show("+c", type(+c));
        show("~s", type(~s));
        show("b++", type(b++));
        show("--c", type(--c));
        show("b += 1", type(b += 1));
        show("(b)", type((b)));
        show("i + l", type(i + l));
        show("l + f", type(l + f));
        show("f + d", type(f + d));
        show("i / f", type(i / f));
        show("i * 1.0", type(i * 1.0));
        show("b % l", type(b % l));
        show("b << l", type(b << l));
        show("l >> b", type(l >> b));
        show("c << 1", type(c << 1));
        show("b & s", type(b & s));
        show("i | l", type(i | l));
        show("i < d", type(i < d));
        show("(short) i", type((short) i));
        show("1", type(1));
        show("1L", type(1L));
        show("1f", type(1f));
        show("1.0", type(1.0));
        show("'x'", type('x'));
        show("c + text", type(c + "!"));

        // The conditional operator has its own rules.
        show("yes ? b : s", type(yes ? b : s));
        show("yes ? b : c", type(yes ? b : c));
        show("yes ? b : i", type(yes ? b : i));
        show("yes ? b : 100", type(yes ? b : 100));
        show("yes ? b : 1000", type(yes ? b : 1000));
        show("yes ? c : 0", type(yes ? c : 0));
        show("yes ? c : i", type(yes ? c : i));
        show("yes ? 'a' : 0", type(yes ? 'a' : 0));
        show("yes ? 'a' : -1", type(yes ? 'a' : -1));
        show("no ? 'a' : 98", type(no ? 'a' : 98));
        show("yes ? s : 'a'", type(yes ? s : 'a'));
        show("yes ? 1 : 2L", type(yes ? 1 : 2L));
        show("yes ? 1 : 2.0", type(yes ? 1 : 2.0));
        show("yes ? 1 : 2f", type(yes ? 1 : 2f));
        show("yes ? l : f", type(yes ? l : f));
        show("no ? 1 : 'b'", type(no ? 1 : 'b'));
        show("no ? i : 'b'", type(no ? i : 'b'));
        final int constant = 5;
        show("yes ? c : constant", type(yes ? c : constant));

        // Boxed operands are unboxed when the other side is a number too.
        Integer boxedInt = 1;
        Double boxedDouble = 2.0;
        Object one = yes ? 1 : 2.0;
        Object two = yes ? boxedInt : boxedDouble;
        Object three = yes ? 1 : "text";
        Object four = yes ? 'x' : 1;
        Object five = no ? 1.5f : 10L;
        System.out.println(one + " " + two + " " + three + " " + four + " " + five);
        Object six;
        if (yes) six = boxedInt;
        else six = boxedDouble;
        System.out.println(six);

        System.out.println(yes ? 1 : 0.0);
        System.out.println("x" + (yes ? 1 : 0.0));
        System.out.println(yes ? null : 0);
        System.out.println((yes ? 1 : 2) / 2);
        System.out.println((yes ? 1 : 2.0) / 2);
        System.out.println((char) (yes ? c + 1 : c));

        int hundred = 100;
        System.out.println(hundred * 1.1 + " " + (int) (hundred * 1.1) + " " + hundred * 11 / 10);
        System.out.println(1 / 3 + 1 / 3.0 + 1 / 3f);
        System.out.println(5 / 2 + 5 / 2.0 + 5 % 2);
        System.out.println('a' + 1 + 1L + 1f + 1.0);
        System.out.println(Integer.MAX_VALUE + 1 + 1L);
        System.out.println(1L + Integer.MAX_VALUE + 1);
        System.out.println(Integer.MAX_VALUE + 1.0f);
        System.out.println(Integer.MAX_VALUE + 1.0);
        System.out.println(Long.MAX_VALUE + 1.0f);
    }
}
