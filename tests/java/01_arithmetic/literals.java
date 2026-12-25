// style: top-level
// uses: hexadecimal floating-point literals (last section)

void show(String name, long value) {
    System.out.println(name + " = " + value);
}

void main() {
    show("1_000_000", 1_000_000);
    show("0x1F", 0x1F);
    show("0Xff", 0Xff);
    show("0xCAFE_BABE", 0xCAFE_BABE);
    show("0xFFFFFFFF", 0xFFFFFFFF);
    show("0xFFFFFFFFL", 0xFFFFFFFFL);
    show("0x7fff_ffff", 0x7fff_ffff);
    show("0x80000000", 0x80000000);
    show("0xFFFF_FFFF_FFFF_FFFFL", 0xFFFF_FFFF_FFFF_FFFFL);
    show("0x8000000000000000L", 0x8000000000000000L);
    show("017", 017);
    show("0", 0);
    show("00", 00);
    show("0777", 0777);
    show("0_17", 0_17);
    show("037777777777", 037777777777);
    show("0b1010", 0b1010);
    show("0B1111_0000", 0B1111_0000);
    show("0b11111111111111111111111111111111", 0b11111111111111111111111111111111);
    show("0b1L << 40", 0b1L << 40);
    show("2147483647", 2147483647);
    show("-2147483648", -2147483648);
    show("9223372036854775807L", 9223372036854775807L);
    show("-9223372036854775808L", -9223372036854775808L);
    show("5l", 5l);

    System.out.println(1.0);
    System.out.println(1.);
    System.out.println(.5);
    System.out.println(1e3);
    System.out.println(1E-3);
    System.out.println(1.5e+2);
    System.out.println(1_0.2_5);
    System.out.println(3f);
    System.out.println(3.25F);
    System.out.println(3d);
    System.out.println(3D);
    System.out.println(1e10f);
    System.out.println(0x10 + 010 + 0b10 + 10);
    System.out.println(00.5);
    System.out.println(1e0);
    System.out.println(0e5);
    System.out.println(09.5);
    System.out.println(12345678901234567890.0);

    System.out.println('a');
    System.out.println('\'');
    System.out.println('"');
    System.out.println('\\');
    System.out.println("tab[\t]");
    System.out.println("quote \" and ' and \' and backslash \\");
    System.out.println("two\nlines");
    System.out.println("unicode \u0041\u0062\u0063");
    System.out.println("octal \101\102\60\7".length());
    System.out.println("\1234".length() + " " + (int) "\1234".charAt(0) + " " + "\1234".charAt(1));
    System.out.println("\400".length());
    System.out.println((int) '\n' + " " + (int) '\t' + " " + (int) '\r' + " " + (int) '\0' + " " + (int) '\b' + " " + (int) '\f');
    System.out.println("[\s]");
    System.out.println("");
    System.out.println("// not a comment /* nor this */");
    System.out.println(/* a comment */ "after a comment" /* another // one */);
    System.out.println("a" + /* in the middle */ "b"); // and at the end

    System.out.println(true);
    System.out.println(!false);
    System.out.println("null as text: " + null);

    System.out.println(Byte.MIN_VALUE + " " + Byte.MAX_VALUE);
    System.out.println(Short.MIN_VALUE + " " + Short.MAX_VALUE);
    System.out.println(Integer.MIN_VALUE + " " + Integer.MAX_VALUE);
    System.out.println(Long.MIN_VALUE + " " + Long.MAX_VALUE);
    System.out.println(Float.MIN_VALUE + " " + Float.MAX_VALUE);
    System.out.println(Double.MIN_VALUE + " " + Double.MAX_VALUE);
    System.out.println(Integer.SIZE + " " + Long.SIZE + " " + Integer.BYTES + " " + Double.BYTES);

    // Hexadecimal floating point: the exponent after `p` is a power of two.
    System.out.println(0x1p3);
    System.out.println(0x1.8p1);
    System.out.println(0x.8p0);
    System.out.println(0x1.fffffep127f);
    System.out.println(0x1p-1074);
}
