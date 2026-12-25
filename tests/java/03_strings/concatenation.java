// style: class
// `+` adds from left to right and turns into text as soon as one side is a String.
public class Concatenation {
    static class Money {
        final int cents;

        Money(int cents) { this.cents = cents; }

        @Override
        public String toString() { return cents / 100 + "." + cents / 10 % 10 + cents % 10; }
    }

    static class Silent {
        @Override
        public String toString() { return null; }
    }

    static int counter = 0;

    static String tick(String s) {
        counter++;
        return s + counter;
    }

    public static void main(String[] args) {
        System.out.println(1 + 2 + "a");
        System.out.println("a" + 1 + 2);
        System.out.println("a" + (1 + 2));
        System.out.println(1 + 2 + "a" + 1 + 2);
        System.out.println(1 + "" + 2);
        System.out.println('a' + 1 + "b");
        System.out.println("b" + 'a' + 1);
        System.out.println('a' + 'b' + "c");
        System.out.println("" + 'a' + 'b');
        System.out.println((char) ('a' + 1) + "b");
        System.out.println('a' + "" + 'b');
        System.out.println("sum " + 1 + 1);
        System.out.println("product " + 2 * 3);
        System.out.println("minus " + -1 + " " + +1 + " " + - -1);
        System.out.println("shift " + (1 << 3) + ", less " + (1 < 2) + ", not " + !true);
        System.out.println(1 + 1L + 1.5 + "x" + 1 + 1L + 1.5);
        System.out.println("float " + 1.0f + ", double " + 1.0 + ", big " + 1e10 + ", small " + 1e-5 + ", minus zero " + -0.0);
        System.out.println("long " + Long.MIN_VALUE + ", byte " + (byte) 200 + ", short " + (short) 70000);
        System.out.println(true + "/" + false);
        System.out.println("a" + null);
        System.out.println(null + "a");

        String nothing = null;
        System.out.println(nothing + "x");
        System.out.println("x" + nothing);
        System.out.println(nothing + nothing);
        nothing += "y";
        System.out.println(nothing);
        String again = null;
        again += null;
        System.out.println(again + " has length " + again.length());
        Integer noNumber = null;
        Object noObject = null;
        System.out.println("boxed " + noNumber + ", object " + noObject);

        String s = "a";
        s += 1;
        s += 'b';
        s += 2.5;
        s += true;
        s += 'c' + 1;
        s += "" + 'c' + 1;
        System.out.println(s);
        s = "start";
        s += 1 + 2 + "three" + 4 + 5;
        System.out.println(s);
        s = "x";
        s = s + s + s;
        s += s;
        System.out.println(s + " " + s.length());

        Money price = new Money(1905);
        System.out.println("price " + price);
        System.out.println(price + " is the price, half is " + new Money(price.cents / 2));
        System.out.println("silent " + new Silent());
        System.out.println(new Silent() + " and " + null);
        Object o = 42;
        System.out.println("object " + o + ", as text " + o.toString() + "!");

        // The parts are evaluated in order, each exactly once.
        System.out.println(tick("a") + tick("b") + counter + tick("c"));
        int i = 5;
        System.out.println("i " + i++ + " " + i + " " + ++i + " " + i-- + " " + i);
        System.out.println("i " + (i = 9) + " " + i);
        String t = "old";
        System.out.println(t + (t = "new") + t);

        System.out.println("conditional " + (i > 5 ? "big" : "small") + " " + (i > 5 ? 65 : 'x') + " " + (i > 5 ? 'x' : i));
        System.out.println("nested " + ("(" + ("[" + 1 + "]") + ")"));
        System.out.println("char array " + String.valueOf(new char[] {'o', 'k'}) + ", length " + "abc".length() + 1);

        String constant = "con" + "stant " + 1 + 2 + 'x' + true + 1.0;
        System.out.println(constant);
        System.out.println(("con" + "cat").equals("concat") + " " + "concat".equals("con" + "ca" + 't'));

        String text = "";
        for (int k = 0; k < 10; k++) text += k + (k < 9 ? "," : ".");
        System.out.println(text);
        text = "";
        for (char c = 'a'; c < 'f'; c++) text = c + text;
        System.out.println(text);
        long total = 0;
        String longText = "";
        for (int k = 0; k < 200; k++) longText += k;
        for (int k = 0; k < longText.length(); k++) total += longText.charAt(k) - '0';
        System.out.println(longText.length() + " " + total);
    }
}
