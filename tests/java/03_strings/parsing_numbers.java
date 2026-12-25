// style: class
// Between text and numbers, in both directions.
public class ParsingNumbers {
    static void parseInt(String s) {
        try {
            System.out.println("[" + s + "] -> " + Integer.parseInt(s));
        } catch (NumberFormatException e) {
            System.out.println("[" + s + "] is not an int");
        }
    }

    static void parseDouble(String s) {
        try {
            System.out.println("[" + s + "] -> " + Double.parseDouble(s));
        } catch (NumberFormatException e) {
            System.out.println("[" + s + "] is not a double");
        }
    }

    public static void main(String[] args) {
        String[] ints = {
            "0", "42", "-42", "+7", "007", "-0", "2147483647", "-2147483648", "2147483648", "-2147483649", "",
            " 5", "5 ", "1_000", "1,000", "12a", "0x10", "1.0", "-", "+", "--5", "99999999999999999999"
        };
        for (String s : ints) parseInt(s);

        String[] doubles = {
            "0", "1", "-1.5", "+2.5", ".5", "5.", "1e3", "1E-3", "1.5e+2", "  3.25  ", "1e400", "-1e400", "1e-400",
            "NaN", "Infinity", "-Infinity", "1.5f", "1.5d", "0x1p3", "", " ", "abc", "1,5", "1.2.3", "1e", "infinity",
            "0.1", "123456789012345678901234567890", "4.9e-324", "9007199254740993", "0.30000000000000004"
        };
        for (String s : doubles) parseDouble(s);

        System.out.println("radix " + Integer.parseInt("ff", 16) + " " + Integer.parseInt("-1010", 2) + " "
            + Integer.parseInt("zz", 36) + " " + Integer.parseInt("777", 8) + " " + Integer.parseInt("7FFFFFFF", 16));
        System.out.println("long " + Long.parseLong("9223372036854775807") + " " + Long.parseLong("-5") + " "
            + Long.parseLong("7fffffffffffffff", 16));
        System.out.println("small " + Byte.parseByte("-128") + " " + Short.parseShort("32767") + " " + Float.parseFloat("0.1"));
        try {
            Byte.parseByte("128");
        } catch (NumberFormatException e) {
            System.out.println("128 is not a byte");
        }
        System.out.println("boolean " + Boolean.parseBoolean("true") + " " + Boolean.parseBoolean("TRUE") + " "
            + Boolean.parseBoolean("yes") + " " + Boolean.parseBoolean("") + " " + Boolean.parseBoolean(null));
        System.out.println("valueOf " + (Integer.valueOf("12") + 1) + " " + (Double.valueOf("1.5") + 1) + " "
            + Integer.valueOf(7));
        System.out.println("unsigned " + Integer.parseUnsignedInt("4294967295") + " " + Integer.toUnsignedString(-1) + " "
            + Integer.toUnsignedLong(-1));

        System.out.println("binary " + Integer.toBinaryString(0) + " " + Integer.toBinaryString(10) + " "
            + Integer.toBinaryString(-8));
        System.out.println("hex " + Integer.toHexString(255) + " " + Integer.toHexString(-1) + " " + Integer.toHexString(0));
        System.out.println("octal " + Integer.toOctalString(8) + " " + Integer.toOctalString(-1));
        System.out.println("long hex " + Long.toHexString(-1L) + " " + Long.toHexString(1L << 40));
        System.out.println("long binary " + Long.toBinaryString(5L) + " " + Long.toBinaryString(-1L).length());
        System.out.println("toString " + Integer.toString(255, 16) + " " + Integer.toString(-255, 16) + " "
            + Integer.toString(5, 2) + " " + Integer.toString(35, 36) + " " + Integer.toString(-9) + " "
            + Long.toString(100L, 7));
        System.out.println("minimum " + Integer.toString(Integer.MIN_VALUE) + " " + Integer.toString(Integer.MIN_VALUE, 2)
            + " " + Integer.toBinaryString(Integer.MIN_VALUE));

        System.out.println("compare " + Integer.compare(3, 5) + " " + Integer.compare(5, 5) + " " + Integer.compare(9, 5)
            + " " + Long.compare(-1, 1) + " " + Integer.compareUnsigned(-1, 1) + " " + Boolean.compare(true, false));
        System.out.println("max " + Integer.max(3, 5) + " " + Integer.min(3, 5) + " " + Integer.sum(3, 5) + " "
            + Double.max(1, 2.5));
        System.out.println("divideUnsigned " + Integer.divideUnsigned(-1, 2) + " " + Integer.remainderUnsigned(-1, 10));

        Integer boxed = 300;
        System.out.println("conversions " + boxed.byteValue() + " " + boxed.doubleValue() + " " + boxed.longValue() + " "
            + Double.valueOf(3.99).intValue() + " " + Double.valueOf(-3.99).longValue());
        System.out.println("equals " + boxed.equals(300) + " " + boxed.equals(301) + " " + Double.valueOf(1).equals(1.0));
        System.out.println("compareTo " + boxed.compareTo(5) + " " + Double.valueOf(1).compareTo(2.0));
        System.out.println("hash " + Integer.hashCode(-7) + " " + Long.hashCode(1L << 32) + " " + Boolean.hashCode(true) + " "
            + Boolean.hashCode(false) + " " + Double.hashCode(1.0) + " " + Double.hashCode(0.1));
        System.out.println("bits " + Double.doubleToLongBits(1.0) + " " + Double.longBitsToDouble(4611686018427387904L) + " "
            + Float.floatToIntBits(1f) + " " + Float.intBitsToFloat(0x40490fdb));

        int total = 0;
        for (String part : "10,-20,30,x,40".split(",")) {
            try {
                total += Integer.parseInt(part);
            } catch (NumberFormatException e) {
                total += 1000;
            }
        }
        System.out.println("total " + total);
        String digits = "" + 9876543210L;
        long back = 0;
        for (int i = 0; i < digits.length(); i++) back = back * 10 + (digits.charAt(i) - '0');
        System.out.println(back + " " + (back == Long.parseLong(digits)));
    }
}
