// style: class
import java.util.*;
import java.util.regex.*;

public class Regex {
    static void show(String regex, int flags, String... texts) {
        System.out.println("--- " + regex + (flags == 0 ? "" : " flags " + flags));
        Pattern p;
        try {
            p = Pattern.compile(regex, flags);
        } catch (PatternSyntaxException e) {
            System.out.println(e.getMessage());
            return;
        }
        for (String text : texts) {
            Matcher m = p.matcher(text);
            StringBuilder out = new StringBuilder();
            out.append(m.matches()).append(' ').append(m.reset().lookingAt()).append(':');
            m.reset();
            while (m.find()) {
                out.append(' ').append(m.start()).append('-').append(m.end());
                for (int g = 1; g <= m.groupCount(); g++) out.append('[').append(m.group(g)).append(']');
            }
            out.append(" split ").append(Arrays.toString(p.split(text))).append(Arrays.toString(p.split(text, 3)));
            out.append(Arrays.toString(p.split(text, -1)));
            System.out.println(out);
        }
    }

    static void random() {
        Random r = new Random(7);
        String[] atoms = {"a", "b", "c", "[ab]", "[^a]", ".", "\\w", "(a)", "(b|c)", "(ab|a)", "(?:a|bc)", "^", "$", "\\b", "(a*)", "(b?c)"};
        String[] counts = {"", "", "", "", "*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,2}?", "*+", "++"};
        for (int i = 0; i < 400; i++) {
            StringBuilder regex = new StringBuilder();
            int n = 1 + r.nextInt(4);
            for (int j = 0; j < n; j++) {
                String atom = atoms[r.nextInt(atoms.length)];
                regex.append(atom);
                String count = counts[r.nextInt(counts.length)];
                // Java keeps the old text of groups in possessive parts that did not match.
                if (atom.startsWith("(") && (count.equals("*+") || count.equals("++"))) count = "";
                if (!"^$\\b".contains(atom)) regex.append(count);
                if (r.nextInt(8) == 0 && j < n - 1) regex.append('|');
            }
            String[] texts = new String[3];
            for (int j = 0; j < 3; j++) {
                StringBuilder text = new StringBuilder();
                int length = r.nextInt(8);
                for (int k = 0; k < length; k++) text.append("abc ".charAt(r.nextInt(4)));
                texts[j] = text.toString();
            }
            show(regex.toString(), 0, texts);
        }
    }

    public static void main(String[] args) {
        show("", 0, "", "abc");
        show(",", 0, "", ",", "a,b,,c,,", ",a");
        show("\\s*,\\s*", 0, "a , b,c ,  d");
        show("(\\d+)-(\\d+)", 0, "10-20 and 3-4", "none");
        show("[a-c&&[^b]]+", 0, "abcacb");
        show("[^\\d\\s]+", 0, "ab 12 cd3");
        show("[]a]+", 0, "a]b");
        show("[a-]+", 0, "a-b-");
        show("[\\[\\]]", 0, "x[1]");
        show("\\p{Upper}\\p{Lower}*", 0, "Hello World ABC");
        show("\\p{L}+", 0, "Grüße an María 12");
        show("\\P{L}+", 0, "Grüße an María 12");
        show("\\p{Punct}", 0, "a.b,c!");
        show("hello", Pattern.CASE_INSENSITIVE, "Hello HELLO hellO");
        show("[a-f]+", Pattern.CASE_INSENSITIVE, "ABCxyzDEF");
        show("ü", Pattern.CASE_INSENSITIVE, "ü Ü");
        show("ü", Pattern.CASE_INSENSITIVE | Pattern.UNICODE_CASE, "ü Ü");
        show("^\\w+$", Pattern.MULTILINE, "one\ntwo\r\nthree\n");
        show("^\\w+$", 0, "one\ntwo", "one\n", "one");
        show("a.c", 0, "a\nc abc");
        show("a.c", Pattern.DOTALL, "a\nc abc");
        show("(?i)abc(?-i)D", 0, "ABCD abcd aBcD");
        show("(?i:a)b", 0, "Ab AB ab");
        show("a b # comment\n c", Pattern.COMMENTS, "abc a b c");
        show("a.b*", Pattern.LITERAL, "a.b* axbb");
        show("\\Qa.b\\E+", 0, "a.bb a.b axb");
        show("(?<=\\$)\\d+", 0, "$12 13 $4");
        show("(?<!\\$)\\b\\d+", 0, "$12 13 $4");
        show("\\w+(?=!)", 0, "hi! there you!");
        show("\\w+(?!!)\\b", 0, "hi! there you!");
        show("(\\w)\\1", 0, "hello bookkeeper");
        show("(?<first>\\w)(?<second>\\w)\\k<first>", 0, "abaxyx");
        show("(?>a+)b", 0, "aaab aab");
        show("a++b", 0, "aaab");
        show("a*+a", 0, "aaa");
        show("(a+)+b", 0, "aaaaab", "aaaa");
        show("(a|ab)(c|bcd)(d*)", 0, "abcd");
        show("(a*)*", 0, "aab", "b");
        show("(a*)+", 0, "aab", "b");
        show("(a|b)*?c", 0, "abac");
        show("\\bfoo\\b", 0, "foo food foo");
        show("\\Bo", 0, "foo oo");
        show("x*", 0, "axxb");
        show("\\R", 0, "a\nb\r\nc\rd");
        show("\\h+\\v*", 0, "a \t\nb");
        show("\\x41\\u0042\\t\\0101", 0, "AB\tA");
        show("(\\+|-)?\\d+(\\.\\d+)?([eE][+-]?\\d+)?", 0, "3.14 -2e10 +7 .5");
        show("\"([^\"\\\\]|\\\\.)*\"", 0, "say \"hi \\\"you\\\"\" and \"x\"");
        show("([a-zA-Z0-9._]+)@([a-z]+)\\.(com|org)", 0, "me@site.com, you.too@place.org");

        for (String wrong : new String[] {"(", "a(b", ")", "a)", "[", "[a", "*", "a**", "+a", "?", "a{", "a{2,1}", "a{2", "\\", "\\y",
                "[b-a]", "(?<1a>x)", "(?<a>x)(?<a>y)", "\\k<no>", "(?z)", "\\p{Nothing}", "\\xg", "(?<=a*)b"}) {
            show(wrong, 0);
        }

        System.out.println("a1b2".replaceAll("[0-9]", "<$0>") + " " + "a1b2".replaceFirst("[0-9]", "") + " " + "x".replaceAll("", "-"));
        System.out.println("John Smith".replaceAll("(\\w+) (\\w+)", "$2, $1") + " " + "a.b".replaceAll(".", "\\$"));
        System.out.println("a-b".replaceAll("(?<l>\\w)-(?<r>\\w)", "${r}-${l}") + " " + Matcher.quoteReplacement("$1\\"));
        Matcher m = Pattern.compile("\\d+").matcher("1 + 22 + 333");
        StringBuilder sb = new StringBuilder();
        while (m.find()) m.appendReplacement(sb, String.valueOf(Integer.parseInt(m.group()) * 2));
        m.appendTail(sb);
        System.out.println(sb + " " + Pattern.compile("\\w").matcher("ab c").replaceAll(r -> r.group().toUpperCase()));
        System.out.println(Pattern.quote("a.b") + " " + Pattern.matches(Pattern.quote("a.b"), "a.b") + " " + Pattern.quote("x\\Ey"));
        try {
            m = Pattern.compile("a").matcher("b");
            m.group();
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage());
        }
        try {
            "a".replaceAll("a", "$1");
        } catch (IndexOutOfBoundsException e) {
            System.out.println(e.getMessage());
        }
        try {
            "a".replaceAll("a", "$");
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
        System.out.println(m.reset("aba").find() + " " + m.find() + " " + m.find() + " " + m.find() + " " + m.find(1) + m.start());
        random();
        // Long texts must not need deep recursion for simple patterns.
        String text = "ab".repeat(20000);
        System.out.println(text.matches("[ab]*") + " " + text.replaceAll("a.", "x").length() + " " + text.matches("(ab)*"));
    }
}
