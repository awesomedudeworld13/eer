// style: class
import java.util.*;

/** Wrong arguments for methods of text and numbers, and a few unusual right ones. */
public class WrongArguments {
    interface Call {
        Object run();
    }

    static void show(Call call) {
        try {
            System.out.println(call.run());
        } catch (RuntimeException e) {
            System.out.println(e);
        }
    }

    static void text() {
        String s = "abc";
        char[] cs = {'a', 'b', 'c'};
        char[] two = new char[2];
        show(() -> s.charAt(3));
        show(() -> s.charAt(-1));
        show(() -> s.substring(4));
        show(() -> s.substring(2, 1));
        show(() -> s.substring(-1, 2));
        show(() -> s.subSequence(1, 5));
        show(() -> s.codePointAt(3));
        show(() -> s.codePointBefore(0));
        show(() -> s.codePointCount(2, 5));
        show(() -> s.offsetByCodePoints(1, 5));
        show(() -> s.repeat(-1));
        show(() -> {
            s.getChars(0, 3, two, 0);
            return two;
        });
        show(() -> {
            s.getChars(2, 1, two, 0);
            return two;
        });
        show(() -> new String(cs, 1, 3));
        show(() -> new String(cs, -1, 1));
        show(() -> new String(cs, 1, -1));
        show(() -> String.valueOf(cs, 2, 2));
        show(() -> s.indexOf("b", 0, 9));
        show(() -> s.indexOf('b', 2, 1));
        show(() -> new String(new int[] {65, -1}, 0, 2));
        show(() -> s.equalsIgnoreCase(null));
        show(() -> "a\\q".translateEscapes());
        show(() -> "a\\".translateEscapes());
        show(() -> Character.toString(-1));
    }

    static void builder() {
        StringBuilder b = new StringBuilder("abc");
        char[] cs = {'a', 'b', 'c'};
        char[] two = new char[2];
        show(() -> b.charAt(3));
        show(() -> b.charAt(-1));
        show(() -> b.substring(4));
        show(() -> b.substring(2, 1));
        show(() -> b.substring(1, 9));
        show(() -> b.subSequence(1, 5));
        show(() -> b.deleteCharAt(3));
        show(() -> b.delete(2, 1));
        show(() -> b.delete(4, 5));
        show(() -> b.delete(-1, 1));
        show(() -> b.insert(4, "x"));
        show(() -> b.insert(-1, 'x'));
        show(() -> b.insert(9, 5));
        show(() -> b.replace(4, 5, "x"));
        show(() -> b.replace(2, 1, "x"));
        show(() -> b.replace(-1, 1, "x"));
        show(() -> {
            b.setCharAt(3, 'x');
            return b;
        });
        show(() -> {
            b.setLength(-1);
            return b;
        });
        show(() -> b.append("abc", 2, 5));
        show(() -> b.append(cs, 2, 5));
        show(() -> b.append(cs, 2, -1));
        show(() -> b.insert(1, cs, 2, 5));
        show(() -> b.insert(1, "abc", 3, 2));
        show(() -> b.codePointAt(3));
        show(() -> b.codePointBefore(0));
        show(() -> new StringBuilder(-1));
        show(() -> {
            b.getChars(0, 3, two, 0);
            return two;
        });
        show(() -> {
            b.getChars(2, 9, two, 0);
            return two;
        });
        show(() -> {
            b.getChars(2, 1, two, 0);
            return two;
        });
        show(() -> b.repeat("x", -1));
        show(() -> b.repeat(-5, 1));
        show(() -> b.appendCodePoint(-1));
        show(() -> b.codePointCount(2, 9));
        show(() -> b.offsetByCodePoints(1, 9));
    }

    static void numbers() {
        show(() -> Integer.parseInt(""));
        show(() -> Integer.parseInt(null));
        show(() -> Integer.parseInt("99999999999"));
        show(() -> Integer.parseInt("-"));
        show(() -> Integer.parseInt("12", 1));
        show(() -> Integer.parseInt("12", 37));
        show(() -> Integer.parseInt("zz", 35));
        show(() -> Integer.parseInt("12x", 10));
        show(() -> Integer.parseInt("a12b", 1, 5, 10));
        show(() -> Integer.parseInt("a12b", 1, 4, 10));
        show(() -> Integer.parseInt("a12b", 1, 3, 10));
        show(() -> Integer.parseInt("a12b", 3, 1, 10));
        show(() -> Integer.parseInt("99999999999", 16));
        show(() -> Integer.parseInt("a9999999999b", 1, 11, 16));
        show(() -> Integer.decode("0x"));
        show(() -> Integer.decode(""));
        show(() -> Integer.decode("-0x80000000"));
        show(() -> Integer.decode("0x80000000"));
        show(() -> Integer.decode("#ff"));
        show(() -> Integer.decode("010"));
        show(() -> Integer.decode("+-1"));
        show(() -> Integer.decode("--1"));
        show(() -> Integer.decode("09"));
        show(() -> Long.decode("0xffffffffffffffff"));
        show(() -> Long.decode("-0x8000000000000000"));
        show(() -> Short.decode("40000"));
        show(() -> Byte.decode("-129"));
        show(() -> Integer.parseUnsignedInt("4294967295"));
        show(() -> Integer.parseUnsignedInt("4294967296"));
        show(() -> Integer.parseUnsignedInt("-1"));
        show(() -> Integer.parseUnsignedInt(""));
        show(() -> Integer.parseUnsignedInt("x"));
        show(() -> Integer.parseUnsignedInt(null));
        show(() -> Integer.parseUnsignedInt("ffffffff", 16));
        show(() -> Long.parseUnsignedLong("18446744073709551615"));
        show(() -> Long.parseUnsignedLong("18446744073709551616"));
        show(() -> Long.parseUnsignedLong("-1"));
        show(() -> Long.parseUnsignedLong("ffffffffffffffff", 16));
        show(() -> Long.parseUnsignedLong("10000000000000000", 16));
        show(() -> Long.parseUnsignedLong("zz"));
        show(() -> Long.parseUnsignedLong(""));
        show(() -> Long.parseLong(""));
        show(() -> Long.parseLong(null));
        show(() -> Long.parseLong("12L"));
        show(() -> Long.parseLong("9223372036854775808"));
        show(() -> Long.parseLong("12", 99));
        show(() -> Long.parseLong("x12y", 1, 3, 10));
        show(() -> Long.parseLong("x12y", 1, 4, 10));
        show(() -> Byte.parseByte("128"));
        show(() -> Byte.parseByte(""));
        show(() -> Byte.parseByte("x"));
        show(() -> Byte.parseByte("-128"));
        show(() -> Byte.parseByte("200", 16));
        show(() -> Short.parseShort("32768"));
        show(() -> Short.parseShort("7fff", 16));
        show(() -> Byte.valueOf("300"));
        show(() -> Short.valueOf("70000"));
        show(() -> Double.parseDouble(""));
        show(() -> Double.parseDouble(" "));
        show(() -> Double.parseDouble("x"));
        show(() -> Double.parseDouble("1.2.3"));
        show(() -> Double.parseDouble("1e"));
        show(() -> Double.parseDouble("0x1p3"));
        show(() -> Double.parseDouble("0x1"));
        show(() -> Double.parseDouble("1_0"));
        show(() -> Double.parseDouble("1,5"));
        show(() -> Double.parseDouble("nan"));
        show(() -> Double.parseDouble("-Infinity"));
        show(() -> Double.parseDouble("infinity"));
        show(() -> Double.parseDouble("1f"));
        show(() -> Double.parseDouble("1dd"));
        show(() -> Double.parseDouble("."));
        show(() -> Double.parseDouble(".."));
        show(() -> Double.parseDouble("+"));
        show(() -> Double.parseDouble(".5"));
        show(() -> Double.parseDouble("5."));
        show(() -> Double.parseDouble("1e400"));
        show(() -> Double.parseDouble("0x1.8p1"));
        show(() -> Double.parseDouble("0x.8p1f"));
        show(() -> Double.parseDouble("--1"));
        show(() -> Double.parseDouble("1e+"));
        show(() -> Double.parseDouble("1 2"));
        show(() -> Double.parseDouble("1e5e5"));
        show(() -> Double.parseDouble("0xg.1p1"));
        show(() -> Float.parseFloat("1.17549429e-38"));
        show(() -> Float.parseFloat("3.4028236e38"));
        show(() -> Float.parseFloat(""));
        show(() -> Float.parseFloat("abc"));
        show(() -> Float.parseFloat("1.00000017881393432617187499"));
        show(() -> Float.valueOf("0.1"));
    }

    static void others() {
        show(() -> Boolean.parseBoolean(null));
        show(() -> Boolean.parseBoolean("TRUE"));
        show(() -> Character.toChars(-1));
        show(() -> Character.digit('a', 1));
        show(() -> Character.forDigit(5, 99) + 0);
        show(() -> Character.getNumericValue('Ⅷ'));
        show(() -> String.join(",", (CharSequence) null));
        show(() -> new StringJoiner(null));
        show(() -> new StringJoiner(",").setEmptyValue(null));
        show(() -> new StringTokenizer("a").nextToken().length());
        show(() -> {
            var x = new StringTokenizer("a");
            x.nextToken();
            return x.nextToken();
        });
        show(() -> Math.toIntExact(1L << 40));
        show(() -> Math.addExact(Integer.MAX_VALUE, 1));
        show(() -> Math.multiplyExact(1L << 40, 1L << 40));
        show(() -> Math.floorMod(5, 0));
        show(() -> Math.negateExact(Integer.MIN_VALUE));
        show(() -> Math.absExact(Long.MIN_VALUE));
        show(() -> Math.clamp(5, 3, 1));
        show(() -> Math.clamp(1.0, 2.0, 1.0));
        show(() -> Math.clamp(1.0, Double.NaN, 1.0));
    }

    public static void main(String[] args) {
        text();
        builder();
        numbers();
        others();
    }
}
