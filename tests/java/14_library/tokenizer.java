import java.util.*;

public class Main {
    static String all(StringTokenizer t) {
        StringBuilder out = new StringBuilder().append(t.countTokens());
        while (t.hasMoreTokens()) out.append('[').append(t.nextToken()).append(']');
        return out.append(t.countTokens()).toString();
    }
    public static void main(String[] args) {
        String[] texts = {"", " ", "one", " 3 14  -7\t8\r\n", "a,b;;c", "é€ ü,é", "~a~\u007F~b", "x@y`z", "日本 語", "a\fb\u00A0c"};
        String[] separators = {" \t\n\r\f", ",", ",; ", "", "~\u007F", "é ", "@`", "€本", "\u0000?@"};
        for (String text : texts) {
            System.out.println(all(new StringTokenizer(text)));
            for (String s : separators) System.out.println(all(new StringTokenizer(text, s)) + " " + all(new StringTokenizer(text, s, true)));
        }
        StringTokenizer t = new StringTokenizer("name: Ada, Bob; 1 2", ":");
        System.out.println(t.nextToken() + "|" + t.nextToken(",") + "|" + t.nextToken(";") + "|" + t.nextToken(" ") + "|" + t.nextToken() + "|" + t.hasMoreTokens() + t.nextToken() + t.hasMoreElements());
        try {
            t.nextToken();
        } catch (NoSuchElementException e) {
            System.out.println("no more");
        }
        Random random = new Random(9);
        int hash = 0;
        for (int i = 0; i < 20_000; i++) {
            StringBuilder a = new StringBuilder(), b = new StringBuilder();
            for (int n = random.nextInt(12); n > 0; n--) a.append("ab ,?@~é€".charAt(random.nextInt(9)));
            for (int n = random.nextInt(4); n > 0; n--) b.append("ab ,?@~é€".charAt(random.nextInt(9)));
            hash = hash * 31 + (all(new StringTokenizer(a.toString(), b.toString())) + all(new StringTokenizer(a.toString(), b.toString(), true))).hashCode();
        }
        System.out.println(hash);
    }
}
