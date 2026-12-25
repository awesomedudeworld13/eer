// style: class
/**
 * Compares what class Character says about all characters, and upper and lower case text.
 * Each number stands for the results of many calls.
 */
public class CharacterTables {
    static long mix(long h, int v) { return h * 1000003 + v; }
    static int b(boolean x) { return x ? 1 : 0; }
    public static void main(String[] args) {
        String[] names = {
            "getType", "toUpperCase", "toLowerCase", "toTitleCase", "getNumericValue", "digit 36", "digit 10", "isLetter",
            "isDigit", "isAlphabetic", "isIdeographic", "isMirrored", "isLowerCase", "isUpperCase", "isTitleCase",
            "isSpaceChar", "isWhitespace", "isJavaIdentifierStart", "isJavaIdentifierPart", "isIdentifierIgnorable",
            "isUnicodeIdentifierStart", "isUnicodeIdentifierPart", "isISOControl", "isDefined", "isLetterOrDigit",
        };
        long[] total = new long[names.length];
        for (int block = 0; block < 0x110000; block += 0x1000) {
            long[] h = new long[names.length];
            for (int c = block; c < block + 0x1000; c++) {
                int[] v = {
                    Character.getType(c), Character.toUpperCase(c), Character.toLowerCase(c), Character.toTitleCase(c),
                    Character.getNumericValue(c), Character.digit(c, 36), Character.digit(c, 10),
                    b(Character.isLetter(c)), b(Character.isDigit(c)), b(Character.isAlphabetic(c)),
                    b(Character.isIdeographic(c)), b(Character.isMirrored(c)), b(Character.isLowerCase(c)),
                    b(Character.isUpperCase(c)), b(Character.isTitleCase(c)), b(Character.isSpaceChar(c)),
                    b(Character.isWhitespace(c)), b(Character.isJavaIdentifierStart(c)),
                    b(Character.isJavaIdentifierPart(c)), b(Character.isIdentifierIgnorable(c)),
                    b(Character.isUnicodeIdentifierStart(c)), b(Character.isUnicodeIdentifierPart(c)),
                    b(Character.isISOControl(c)), b(Character.isDefined(c)), b(Character.isLetterOrDigit(c)),
                };
                for (int i = 0; i < v.length; i++) h[i] = mix(h[i], v[i]);
            }
            for (int i = 0; i < h.length; i++) total[i] = total[i] * 31 + h[i];
        }
        for (int i = 0; i < names.length; i++) System.out.println(names[i] + " " + total[i]);
        for (int block = 0; block < 0x20000; block += 0x400) {
            long u = 0, l = 0, e = 0, w = 0;
            for (int c = block; c < block + 0x400; c++) {
                if (c >= 0xD800 && c < 0xE000 || c == 0) continue;
                String s = "a" + Character.toString(c) + "b", up = s.toUpperCase(), lo = s.toLowerCase();
                u = mix(u, up.hashCode());
                l = mix(l, lo.hashCode());
                e = mix(e, b(s.equalsIgnoreCase(up)) + 2 * b(s.equalsIgnoreCase(lo)) + 4 * b(up.equalsIgnoreCase(lo)));
                if (c < 0x10000) e = mix(e, s.compareToIgnoreCase("aéb"));
                String t = Character.toString(c);
                w = mix(w, t.strip().length() + 5 * t.trim().length() + b(t.isBlank()) * 100);
            }
            // Java counts characters above U+FFFF as two.
            System.out.println(Integer.toHexString(block) + " upper " + u + " lower " + l + " ignore " + e
                + (block < 0x10000 ? " strip " + w : ""));
        }
    }
}
