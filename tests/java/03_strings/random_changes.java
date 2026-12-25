// style: class
import java.nio.charset.StandardCharsets;
import java.util.*;

/**
 * Random text goes through many methods of String and StringBuilder. Only a number for each round
 * is printed, which depends on all results. To find a difference, print them in `note`.
 */
public class RandomChanges {
    static long seed = 12345, results;

    static int next(int n) {
        seed = seed * 6364136223846793005L + 1442695040888963407L;
        return (int) ((seed >>> 33) % n);
    }

    static final String LETTERS = "abcAB  \t.,-_ßäÖéèñЖжя日本語İıſK☃\n\rxyz0123";
    static final String ASCII = "abcABC xyz 0123 .,-\t\n\r";

    static String text(int max, boolean plain) {
        String from = plain ? ASCII : LETTERS;
        StringBuilder text = new StringBuilder();
        for (int n = next(max + 1); n > 0; n--) text.append(from.charAt(next(from.length())));
        return text.toString();
    }

    static void note(Object result) {
        results = results * 31 + String.valueOf(result).hashCode();
    }

    static void strings(String s, String t, String u, char c, boolean plain) {
        int i = next(s.length() + 4) - 2, j = next(s.length() + 4) - 2, k = next(6) - 1;
        note(s.indexOf(t) + " " + s.indexOf(t, i) + " " + s.lastIndexOf(t) + " " + s.lastIndexOf(t, i));
        note(s.indexOf(c) + " " + s.indexOf(c, i) + " " + s.lastIndexOf(c) + " " + s.lastIndexOf(c, i));
        note(s.contains(t) + " " + s.startsWith(t) + " " + s.endsWith(t) + " " + s.startsWith(t, i));
        note(s.replace(t, u) + "|" + s.replace(c, 'q') + "|" + s.replace('a', c) + "|" + s.concat(t));
        note(s.strip() + "|" + s.stripLeading() + "|" + s.stripTrailing() + "|" + s.trim() + "|" + s.isBlank());
        note(s.toUpperCase() + "|" + s.toLowerCase() + "|" + s.repeat(Math.max(k, 0)));
        note(s.indent(k * 2 - 3) + "|" + s.stripIndent() + "|" + (s + "\n  " + u).stripIndent());
        note(Integer.signum(s.compareTo(t)) + " " + s.compareToIgnoreCase(t) + " " + s.hashCode() + " " + s.equals(t));
        note(s.regionMatches(i, t, 0, k) + " " + s.regionMatches(true, i, s.toUpperCase(), i, 3));
        note(s.equalsIgnoreCase(s.toUpperCase()) + " " + s.contentEquals(new StringBuilder(s)));
        try {
            note(s.substring(i) + "|" + s.substring(i, j));
            note(s.charAt(i) + "" + s.codePointAt(j));
        } catch (RuntimeException e) {
            note(e);
        }
        note(String.join(t, s, u, null, c + "") + new StringJoiner(t, "<", ">").add(s).add(u));
        StringTokenizer words = new StringTokenizer(s, t.isEmpty() ? " " : t, next(2) == 0);
        note(words.countTokens());
        while (words.hasMoreTokens()) note(words.nextToken());
        byte[] bytes = s.getBytes(StandardCharsets.UTF_8);
        note(bytes.length + new String(bytes, StandardCharsets.UTF_8));
        char[] chars = s.toCharArray();
        note(new String(chars) + String.valueOf(chars, chars.length / 3, chars.length / 2));
    }

    static void builder(StringBuilder b, char c, boolean plain) {
        int at = next(b.length() + 2), to = next(b.length() + 3), what = next(12);
        String part = text(4, plain);
        try {
            switch (what) {
                case 0 -> b.insert(at, part);
                case 1 -> b.delete(at, to);
                case 2 -> b.replace(at, to, part);
                case 3 -> b.setCharAt(at, c);
                case 4 -> b.deleteCharAt(at);
                case 5 -> b.reverse();
                case 6 -> b.append(to * 1.5).append(c).append(at);
                case 7 -> b.setLength(at);
                case 8 -> b.insert(at, c).insert(0, to);
                case 9 -> note(b.indexOf(part) + " " + b.indexOf(part, at) + " " + b.lastIndexOf(part, at));
                case 10 -> note(b.substring(at) + "|" + b.substring(at, to) + "|" + b.charAt(at));
                default -> b.append(part, next(3), next(4));
            }
        } catch (RuntimeException e) {
            note(e);
        }
        note(b + " " + b.length());
    }

    /** Bytes that are no correct UTF-8. */
    static void wrongBytes() {
        byte[] bytes = new byte[next(12)];
        for (int i = 0; i < bytes.length; i++) {
            int kind = next(10);
            int first = kind < 3 ? 0x61 : kind < 7 ? 0x80 : kind < 9 ? 0xC0 : 0xE0;
            bytes[i] = (byte) (first + next(first == 0x80 ? 64 : 16));
        }
        String s = new String(bytes, StandardCharsets.UTF_8);
        for (int i = 0; i < s.length(); i++) note((int) s.charAt(i));
    }

    public static void main(String[] args) {
        for (int round = 0; round < 40; round++) {
            for (int i = 0; i < 100; i++) {
                boolean plain = next(3) == 0;
                char c = LETTERS.charAt(next(LETTERS.length()));
                String s = text(30, plain);
                strings(s, text(3, plain), text(5, plain), c, plain);
                StringBuilder b = new StringBuilder(s);
                for (int n = 0; n < 6; n++) builder(b, c, plain);
                wrongBytes();
            }
            System.out.println(round + " " + results);
        }
        System.out.println("ΟΔΥΣΣΕΥΣ ΚΑΙ ΣΙΣΥΦΟΣ, Σ. ΑΣ".toLowerCase());
    }
}
