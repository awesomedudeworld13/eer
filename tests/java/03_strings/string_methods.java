// style: class
// The everyday String methods and what they do at the edges.
public class StringMethods {
    static void show(String label, Object value) {
        System.out.println(label + ": [" + value + "]");
    }

    public static void main(String[] args) {
        String s = "Hello, World";
        show("length", s.length());
        show("length of empty", "".length());
        show("charAt first", s.charAt(0));
        show("charAt last", s.charAt(s.length() - 1));
        show("isEmpty", "".isEmpty() + " " + " ".isEmpty() + " " + s.isEmpty());
        show("isBlank", "".isBlank() + " " + " \t\n ".isBlank() + " " + " x ".isBlank());

        show("substring(7)", s.substring(7));
        show("substring(0, 5)", s.substring(0, 5));
        show("substring(0)", s.substring(0));
        show("substring(12)", s.substring(12));
        show("substring(3, 3)", s.substring(3, 3));
        show("substring of substring", s.substring(2, 10).substring(1, 4));

        show("toUpperCase", s.toUpperCase());
        show("toLowerCase", s.toLowerCase());
        show("mixed case", "aB1-zZ_".toUpperCase() + "aB1-zZ_".toLowerCase());
        show("unchanged", s);

        String padded = "  \t two  words \n ";
        show("trim", padded.trim());
        show("strip", padded.strip());
        show("stripLeading", "  x  ".stripLeading());
        show("stripTrailing", "  x  ".stripTrailing());
        show("trim of blanks", "   ".trim());
        show("trim of nothing", "abc".trim());

        show("replace char", s.replace('l', 'L'));
        show("replace missing char", s.replace('q', 'Q'));
        show("replace text", "one two one".replace("one", "three"));
        show("replace with nothing", "banana".replace("an", ""));
        show("replace overlapping", "aaaaa".replace("aa", "b"));
        show("replace dots", "1.2.3".replace(".", ""));
        show("replace special", "a+b*c".replace("+", "$").replace("*", "\\"));
        show("replace nothing", "abc".replace("", "-"));

        show("repeat 3", "ab".repeat(3));
        show("repeat 0", "ab".repeat(0));
        show("repeat empty", "".repeat(5));
        show("concat", "a".concat("b").concat(""));

        show("contains", s.contains("World") + " " + s.contains("world") + " " + s.contains("") + " " + "".contains("a"));
        show("startsWith", s.startsWith("Hell") + " " + s.startsWith("ell") + " " + s.startsWith("") + " "
            + s.startsWith("World", 7));
        show("endsWith", s.endsWith("ld") + " " + s.endsWith("Hello, World!") + " " + s.endsWith(""));

        show("equals", s.equals("Hello, " + "World") + " " + s.equals("hello, world") + " " + s.equals(null));
        show("equals another type", "1".equals(1) + " " + "a".equals('a'));
        show("equalsIgnoreCase", s.equalsIgnoreCase("HELLO, world") + " " + s.equalsIgnoreCase("Hello") + " "
            + s.equalsIgnoreCase(null));

        char[] letters = s.toCharArray();
        letters[0] = 'J';
        show("changed copy", new String(letters));
        show("original", s);
        show("part of an array", new String(letters, 1, 4));
        show("valueOf part", String.valueOf(letters, 7, 3));
        show("copyValueOf", String.copyValueOf(letters, 0, 5));
        letters[1] = '?';
        show("new String()", new String() + new String("copy"));

        show("valueOf int", String.valueOf(42) + String.valueOf(-7L));
        show("valueOf double", String.valueOf(1.50) + " " + String.valueOf(2f));
        show("valueOf char", String.valueOf('x') + String.valueOf((char) 121));
        show("valueOf boolean", String.valueOf(true));
        show("valueOf null", String.valueOf((Object) null));
        show("valueOf object", String.valueOf(new StringBuilder("built")));
        show("toString", s.toString());

        show("indexOf", s.indexOf('o') + " " + s.indexOf("o") + " " + s.indexOf('z'));
        show("lastIndexOf", s.lastIndexOf('o') + " " + s.lastIndexOf("l"));
        show("hashCode", s.hashCode() + " " + "".hashCode() + " " + "a".hashCode() + " " + "polygenelubricants".hashCode());
        show("chained", "  Mixed Case  ".trim().toLowerCase().replace(' ', '_').concat("!").substring(1));
        show("on a literal", "abc".charAt(1) + "abc".substring(2));
        show("formatted", "%d-%s".formatted(5, "x"));

        // Strings never change; methods return new ones.
        String a = "abc";
        String b = a;
        a.toUpperCase();
        a.concat("d");
        a = a + "d";
        show("a and b", a + " " + b);

        String reversed = "";
        for (int i = s.length() - 1; i >= 0; i--) reversed += s.charAt(i);
        show("reversed", reversed);
        int upper = 0;
        for (char c : s.toCharArray()) if (c >= 'A' && c <= 'Z') upper++;
        show("upper case letters", upper);
        String capitalized = "";
        for (String word : "the quick brown fox".split(" ")) {
            capitalized += word.substring(0, 1).toUpperCase() + word.substring(1) + " ";
        }
        show("capitalized", capitalized.trim());
    }
}
