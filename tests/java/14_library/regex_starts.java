import java.util.*;
import java.util.regex.*;

// The search skips to characters that a match can begin with.
public class Main {
    static void show(String pattern, String... texts) {
        for (String text : texts) {
            Matcher m = Pattern.compile(pattern).matcher(text);
            StringBuilder out = new StringBuilder(pattern + ":");
            while (m.find()) out.append(' ').append(m.start()).append('-').append(m.end());
            out.append(" | ").append(text.replaceAll(pattern, "<>")).append(" | ").append(text.replaceAll(pattern, "[$0]"));
            out.append(" | ").append(text.replaceFirst(pattern, "")).append(" | ").append(Arrays.toString(text.split(pattern)));
            System.out.println(out);
        }
    }
    public static void main(String[] args) {
        String[] texts = {"", "a1, b22  c333", "é1 € b2 ü", "cat dog bird cat", "xxcat"};
        for (String pattern : new String[] {"\\d+", "\\s+", "\\d*", "cat|dog", "cat|\\d|", "(\\w)(\\d+)", "(?:b|c)+\\d?", "(?:ab)?c", "(?>c)a", "^a",
                "(?=c)\\w+", "(?!c)\\w", "(?<= )\\w", "é", "[^ -~]", "€|ü", "t$", "(c)?a", "(?i)CAT", "x{2}", "x{0,1}c"}) {
            show(pattern, texts);
        }
        String old = null;
        System.out.println("abc".replaceAll("x", "y") + "a.b".replaceAll("\\.", "\\\\") + "a.b".replaceAll("\\.", "é"));
        try { "abc".replaceAll("b", old); } catch (NullPointerException e) { System.out.println("no replacement"); }
        Matcher m = Pattern.compile("b+").matcher("abbab");
        m.find();
        MatchResult first = m.toMatchResult();
        m.reset("éb").find();
        System.out.println(first.group() + first.start() + m.group() + m.start() + m.replaceAll("-"));
    }
}
