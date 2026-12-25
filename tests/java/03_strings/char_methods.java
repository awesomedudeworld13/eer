// style: top-level
// The static methods of Character, for ASCII.

String flags(char c) {
    String s = "";
    if (Character.isDigit(c)) s += " digit";
    if (Character.isLetter(c)) s += " letter";
    if (Character.isLetterOrDigit(c)) s += " letterOrDigit";
    if (Character.isAlphabetic(c)) s += " alphabetic";
    if (Character.isUpperCase(c)) s += " upper";
    if (Character.isLowerCase(c)) s += " lower";
    if (Character.isWhitespace(c)) s += " whitespace";
    if (Character.isSpaceChar(c)) s += " space";
    if (Character.isISOControl(c)) s += " control";
    return s.isEmpty() ? " none" : s;
}

boolean isIdentifier(String s) {
    if (s.isEmpty() || !Character.isJavaIdentifierStart(s.charAt(0))) return false;
    for (int i = 1; i < s.length(); i++) if (!Character.isJavaIdentifierPart(s.charAt(i))) return false;
    return true;
}

String swapCase(String s) {
    StringBuilder sb = new StringBuilder();
    for (char c : s.toCharArray()) {
        if (Character.isUpperCase(c)) sb.append(Character.toLowerCase(c));
        else if (Character.isLowerCase(c)) sb.append(Character.toUpperCase(c));
        else sb.append(c);
    }
    return sb.toString();
}

void main() {
    for (char c : new char[] {'a', 'z', 'A', 'Z', '0', '9', ' ', '_', '$', '-', '~', '@', '[', '`', '{', '/', ':'}) {
        System.out.println("'" + c + "'" + flags(c));
    }
    System.out.println("tab" + flags('\t'));
    System.out.println("newline" + flags('\n'));
    System.out.println("nul" + flags('\0'));
    System.out.println("delete" + flags((char) 127));

    int[] counts = new int[7];
    for (char c = 0; c < 128; c++) {
        if (Character.isDigit(c)) counts[0]++;
        if (Character.isLetter(c)) counts[1]++;
        if (Character.isLetterOrDigit(c)) counts[2]++;
        if (Character.isUpperCase(c)) counts[3]++;
        if (Character.isLowerCase(c)) counts[4]++;
        if (Character.isWhitespace(c)) counts[5]++;
        if (Character.isISOControl(c)) counts[6]++;
    }
    for (int n : counts) System.out.print(n + " ");
    System.out.println("in ASCII");

    System.out.println(Character.toUpperCase('q') + " " + Character.toLowerCase('Q') + " " + Character.toUpperCase('7')
        + " " + Character.toLowerCase('q'));
    System.out.println(Character.toUpperCase('b') + 1);
    System.out.println((char) (Character.toUpperCase('b') + 1));

    System.out.println("getNumericValue " + Character.getNumericValue('7') + " " + Character.getNumericValue('a') + " "
        + Character.getNumericValue('Z') + " " + Character.getNumericValue('-'));
    System.out.println("digit " + Character.digit('7', 10) + " " + Character.digit('f', 16) + " " + Character.digit('F', 16)
        + " " + Character.digit('g', 16) + " " + Character.digit('8', 8) + " " + Character.digit('z', 36));
    System.out.println("forDigit " + Character.forDigit(7, 10) + " " + Character.forDigit(11, 16) + " "
        + (int) Character.forDigit(16, 16));

    System.out.println(Character.toString('x') + Character.valueOf('y') + String.valueOf('z'));
    System.out.println(Character.toString(97) + Character.toString('a' + 1));
    Character boxed = 'k';
    char unboxed = boxed;
    boxed++;
    System.out.println(boxed + " " + unboxed + " " + boxed.charValue() + " " + (boxed > unboxed) + " " + (boxed + 1));
    System.out.println("equals " + boxed.equals('l') + " " + boxed.equals("l") + " " + boxed.equals(108));
    System.out.println("compare " + Character.compare('a', 'd') + " " + Character.compare('d', 'a') + " "
        + Character.compare('b', 'b') + " " + boxed.compareTo('a'));
    System.out.println("hashCode " + Character.hashCode('a') + " " + boxed.hashCode());
    System.out.println("limits " + (int) Character.MIN_VALUE + " " + (int) Character.MAX_VALUE + " " + Character.MAX_RADIX
        + " " + Character.SIZE + " " + Character.BYTES);

    System.out.println(isIdentifier("name1") + " " + isIdentifier("1name") + " " + isIdentifier("_x$") + " "
        + isIdentifier("a-b") + " " + isIdentifier(""));
    System.out.println(swapCase("Hello World 123"));

    String password = "Secr3t!x";
    boolean upper = false;
    boolean lower = false;
    boolean digit = false;
    boolean special = false;
    for (int i = 0; i < password.length(); i++) {
        char c = password.charAt(i);
        upper |= Character.isUpperCase(c);
        lower |= Character.isLowerCase(c);
        digit |= Character.isDigit(c);
        special |= !Character.isLetterOrDigit(c);
    }
    System.out.println("strong " + (upper && lower && digit && special && password.length() >= 8));

    int sum = 0;
    for (char c : "a1b22c333".toCharArray()) if (Character.isDigit(c)) sum += Character.getNumericValue(c);
    System.out.println("sum of digits " + sum);
}
