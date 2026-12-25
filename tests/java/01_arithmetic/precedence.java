// style: top-level
// Which operator binds tighter, and in which direction equal ones associate.

void line(String text, Object value) {
    System.out.println(text + " = " + value);
}

void main() {
    line("2 + 3 * 4", 2 + 3 * 4);
    line("(2 + 3) * 4", (2 + 3) * 4);
    line("20 - 5 - 3", 20 - 5 - 3);
    line("20 - (5 - 3)", 20 - (5 - 3));
    line("100 / 10 / 5", 100 / 10 / 5);
    line("100 / 10 * 5", 100 / 10 * 5);
    line("17 % 5 * 2", 17 % 5 * 2);
    line("17 * 5 % 2", 17 * 5 % 2);
    line("-3 * -2", -3 * -2);
    line("- -3", - -3);
    line("-(-3)", -(-3));
    line("5 - -3", 5 - -3);
    line("5 + +3", 5 + +3);
    line("~5 + 1", ~5 + 1);
    line("~(5 + 1)", ~(5 + 1));
    line("-~5", -~5);
    line("~-5", ~-5);

    line("1 + 2 << 3", 1 + 2 << 3);
    line("1 + (2 << 3)", 1 + (2 << 3));
    line("1 << 2 + 3", 1 << 2 + 3);
    line("256 >> 2 >> 1", 256 >> 2 >> 1);
    line("256 >> (2 >> 1)", 256 >> (2 >> 1));
    line("-16 >>> 28 + 2", -16 >>> 28 + 2);

    line("6 & 3 | 8", 6 & 3 | 8);
    line("6 & (3 | 8)", 6 & (3 | 8));
    line("1 | 6 ^ 2 & 3", 1 | 6 ^ 2 & 3);
    line("5 ^ 3 & 6", 5 ^ 3 & 6);
    line("(5 ^ 3) & 6", (5 ^ 3) & 6);
    line("5 | 2 ^ 7", 5 | 2 ^ 7);
    line("4 + 3 & 5", 4 + 3 & 5);
    line("1 << 4 & 0x1F", 1 << 4 & 0x1F);

    int x = 5;
    int y = 10;
    line("x < y == true", x < y == true);
    line("x + 1 < y - 1", x + 1 < y - 1);
    line("x > 3 && y < 5 || true", x > 3 && y < 5 || true);
    line("x > 3 && (y < 5 || true)", x > 3 && (y < 5 || true));
    line("true || false && false", true || false && false);
    line("(true || false) && false", (true || false) && false);
    line("true ^ true || true", true ^ true || true);
    line("true | false ^ true & false", true | false ^ true & false);
    line("!false && false", !false && false);
    line("!(false && false)", !(false && false));
    line("(x & 1) == 1", (x & 1) == 1);
    line("true != false == true", true != false == true);
    line("x == 5 & y == 10", x == 5 & y == 10);

    line("x > y ? 1 : x < y ? 2 : 3", x > y ? 1 : x < y ? 2 : 3);
    line("false ? 1 : false ? 2 : 3", false ? 1 : false ? 2 : 3);
    line("true ? false ? 1 : 2 : 3", true ? false ? 1 : 2 : 3);
    line("1 + (true ? 2 : 3) * 4", 1 + (true ? 2 : 3) * 4);
    line("true ? 2 : 3 * 4", true ? 2 : 3 * 4);
    line("x > 3 ? x : y + 100", x > 3 ? x : y + 100);

    int a;
    int b;
    int c;
    a = b = c = 7;
    line("a = b = c = 7", a + b + c);
    a = 1 + (b = 2) * 3;
    line("a = 1 + (b = 2) * 3", a);
    a = b += 5;
    line("a = b += 5", a + " " + b);
    a += b -= c;
    line("a += b -= c", a + " " + b + " " + c);
    boolean flag;
    if (flag = x > 100) line("flag set", flag);
    else line("flag not set", flag);

    x = 5;
    line("x++ + 1", x++ + 1);
    line("x+++y", x+++y);
    line("x", x);
    line("- --x", - --x);
    line("-x--", -x--);
    line("x - -x", x - -x);
    line("x++ * x--", x++ * x--);

    line("(int) 2.9 * 2", (int) 2.9 * 2);
    line("(int) (2.9 * 2)", (int) (2.9 * 2));
    line("(double) 1 / 4", (double) 1 / 4);
    line("-(int) 2.5", -(int) 2.5);
    line("(int) -2.5 + 1", (int) -2.5 + 1);
    line("(byte) 300 + 1", (byte) 300 + 1);
    line("(char) 65 + 1", (char) 65 + 1);

    line("1 + 2 + text", 1 + 2 + "3");
    line("text + 1 + 2", "3" + 1 + 2);
    line("text + 2 * 3", "3" + 2 * 3);
    line("text + (1 + 2) + 3", "t" + (1 + 2) + 3);
    line("text + 'a' + 1", "t" + 'a' + 1);
    line("text == null ? 1 : 2", "" == null ? 1 : 2);
    line("1 + 1 == 2 ? yes : no", 1 + 1 == 2 ? "yes" : "no");

    Object o = "text";
    line("o instanceof String == true", o instanceof String == true);
    line("!(o instanceof Integer)", !(o instanceof Integer));
    line("o instanceof String && x > 0", o instanceof String && x > 0);
    int[] n = {3, 1, 2};
    line("-n[1]++", -n[1]++);
    line("n[n[2]]", n[n[2]]);
    line("n[0] - n[1] * n[2]", n[0] - n[1] * n[2]);
    line("new int[] {4, 5, 6}[1]", new int[] {4, 5, 6}[1]);
    line("new int[7].length + 1", new int[7].length + 1);
}
