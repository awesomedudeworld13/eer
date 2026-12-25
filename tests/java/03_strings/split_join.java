// style: class
import java.util.*;

// split drops empty strings at the end, but not at the beginning.
public class SplitJoin {
    static void show(String label, String[] parts) {
        StringBuilder sb = new StringBuilder(label).append(" -> ").append(parts.length).append(':');
        for (String p : parts) sb.append(" [").append(p).append(']');
        System.out.println(sb);
    }

    public static void main(String[] args) {
        show("a,b,c", "a,b,c".split(","));
        show("abc", "abc".split(","));
        show("(empty)", "".split(","));
        show(",", ",".split(","));
        show(",,,", ",,,".split(","));
        show(",a", ",a".split(","));
        show("a,", "a,".split(","));
        show("a,b,,", "a,b,,".split(","));
        show(",,a,,b,,", ",,a,,b,,".split(","));

        show("limit 2", "a,b,c".split(",", 2));
        show("limit 1", "a,b,c".split(",", 1));
        show("limit 10", "a,b,c,,".split(",", 10));
        show("limit -1", "a,b,,".split(",", -1));
        show("limit 0", "a,b,,".split(",", 0));
        show("limit 3", ",,,,".split(",", 3));

        show("space", "one two  three ".split(" "));
        show("spaces", "one two  three ".split("\\s+"));
        show("leading space", "  one\ttwo\nthree".split("\\s+"));
        show("trimmed", "  one\ttwo\nthree  ".trim().split("\\s+"));
        show("only spaces", "   ".split("\\s+"));
        show("dot", "192.168.0.1".split("\\."));
        show("pipe", "a|b|c".split("\\|"));
        show("plus", "1+2+3".split("\\+"));
        show("two characters", "a, b, c,d".split(", "));
        show("word", "1 and 2 and 3".split(" and "));
        show("arrow", "x->y->z".split("->"));
        show("semicolon", "k=v;q=w".split(";"));
        show("letter", "banana".split("a"));
        show("tab", "a\tb\t\tc".split("\t"));
        show("newline", "l1\nl2\n\nl4\n".split("\n"));
        show("every letter", "abc".split(""));

        System.out.println(String.join(",", "a", "b", "c"));
        System.out.println(String.join("", "a", "b"));
        System.out.println(String.join(", ", "alone"));
        System.out.println("[" + String.join(",") + "]");
        System.out.println(String.join("-", "a", null, ""));
        System.out.println(String.join("/", new String[] {"usr", "lib"}));
        System.out.println(String.join(" ", List.of("from", "a", "list")));
        System.out.println(String.join("+", new ArrayList<String>()) + "|");
        System.out.println(String.join(".", "1-2-3".split("-")));

        StringJoiner joiner = new StringJoiner(", ", "{", "}");
        System.out.println(joiner);
        joiner.add("x").add("y");
        joiner.add("z");
        System.out.println(joiner + " " + joiner.length());
        StringJoiner emptyValue = new StringJoiner(",");
        emptyValue.setEmptyValue("nothing");
        System.out.println(emptyValue);

        String csv = "name,age,city\nAnn,30,Oslo\nBob,,Rome\nCid,25,";
        String[] lines = csv.split("\n");
        String[] header = lines[0].split(",");
        for (int i = 1; i < lines.length; i++) {
            String[] cells = lines[i].split(",", -1);
            String out = "";
            for (int k = 0; k < cells.length; k++) out += header[k] + "=" + (cells[k].isEmpty() ? "?" : cells[k]) + " ";
            System.out.println(out.trim() + " (" + lines[i].split(",").length + " without a limit)");
        }

        String sentence = "  The  quick brown   fox ";
        String[] words = sentence.trim().split("\\s+");
        StringBuilder reversed = new StringBuilder();
        for (int i = words.length - 1; i >= 0; i--) reversed.append(words[i]).append(i > 0 ? " " : "");
        System.out.println(reversed + "|" + words.length);
        int sum = 0;
        for (String n : "3 14 15 92".split(" ")) sum += Integer.parseInt(n);
        System.out.println(sum);
    }
}
