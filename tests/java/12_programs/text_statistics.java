// style: class
import java.util.*;

public class TextStatistics {
    private static final String TEXT = """
        It was the best of times, it was the worst of times, it was the age of wisdom, it was the age of
        foolishness, it was the epoch of belief, it was the epoch of incredulity, it was the season of Light,
        it was the season of Darkness, it was the spring of hope, it was the winter of despair. We had
        everything before us! We had nothing before us?
        """;

    private int characters;
    private int letters;
    private int sentences;
    private final List<String> words = new ArrayList<>();
    private final Map<String, Integer> counts = new HashMap<>();
    private final int[] histogram = new int[26];

    TextStatistics(String text) {
        StringBuilder word = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            characters++;
            if (Character.isLetter(c)) {
                letters++;
                histogram[Character.toLowerCase(c) - 'a']++;
                word.append(Character.toLowerCase(c));
                continue;
            }
            if (c == '.' || c == '!' || c == '?') sentences++;
            finish(word);
        }
        finish(word);
    }

    private void finish(StringBuilder word) {
        if (word.length() == 0) return;
        String w = word.toString();
        words.add(w);
        counts.merge(w, 1, Integer::sum);
        word.setLength(0);
    }

    List<Map.Entry<String, Integer>> mostFrequent(int n) {
        List<Map.Entry<String, Integer>> entries = new ArrayList<>(counts.entrySet());
        entries.sort((a, b) -> {
            int byCount = b.getValue() - a.getValue();
            return byCount != 0 ? byCount : a.getKey().compareTo(b.getKey());
        });
        return entries.subList(0, Math.min(n, entries.size()));
    }

    static List<String> wrap(String text, int width) {
        List<String> lines = new ArrayList<>();
        StringBuilder line = new StringBuilder();
        for (String word : text.trim().split("\\s+")) {
            if (line.length() > 0 && line.length() + 1 + word.length() > width) {
                lines.add(line.toString());
                line.setLength(0);
            }
            if (line.length() > 0) line.append(' ');
            line.append(word);
        }
        if (line.length() > 0) lines.add(line.toString());
        return lines;
    }

    // Spreads the blanks so that both edges are straight; the last line stays as it is.
    static String justify(String line, int width) {
        String[] words = line.split(" ");
        if (words.length == 1) return line;
        int letters = 0;
        for (String w : words) letters += w.length();
        int gaps = words.length - 1;
        int blanks = width - letters;
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < words.length; i++) {
            sb.append(words[i]);
            if (i < gaps) sb.append(" ".repeat(blanks / gaps + (i < blanks % gaps ? 1 : 0)));
        }
        return sb.toString();
    }

    static String capitalize(String s) {
        StringBuilder sb = new StringBuilder();
        boolean start = true;
        for (char c : s.toCharArray()) {
            sb.append(start ? Character.toUpperCase(c) : c);
            start = c == ' ' || c == '-';
        }
        return sb.toString();
    }

    static String replaceWords(String text, Map<String, String> replacements) {
        StringBuilder out = new StringBuilder();
        int at = 0;
        while (at < text.length()) {
            int end = at;
            while (end < text.length() && Character.isLetter(text.charAt(end))) end++;
            if (end == at) {
                out.append(text.charAt(at++));
                continue;
            }
            String word = text.substring(at, end);
            String other = replacements.get(word.toLowerCase());
            if (other == null) out.append(word);
            else out.append(Character.isUpperCase(word.charAt(0)) ? capitalize(other) : other);
            at = end;
        }
        return out.toString();
    }

    public static void main(String[] args) {
        TextStatistics s = new TextStatistics(TEXT);
        System.out.println("characters " + s.characters + ", letters " + s.letters + ", words " + s.words.size() + ", different "
            + s.counts.size() + ", sentences " + s.sentences + ", lines " + TEXT.split("\n").length);
        System.out.printf("letters per word %.3f, words per sentence %.2f%n", (double) s.letters / s.words.size(),
            (double) s.words.size() / s.sentences);
        System.out.println(s.mostFrequent(8));
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < 26; i++) if (s.histogram[i] > 0) sb.append((char) ('a' + i)).append(s.histogram[i]).append(' ');
        System.out.println(sb.toString().trim());
        for (char c : new char[] {'e', 't', 's', 'f'}) System.out.println(c + " " + "=".repeat(s.histogram[c - 'a']));

        String longest = "";
        Set<String> once = new TreeSet<>();
        for (String w : s.words) {
            if (w.length() > longest.length()) longest = w;
            if (s.counts.get(w) == 1) once.add(w);
        }
        System.out.println(longest + " " + once);
        TreeMap<Integer, Integer> lengths = new TreeMap<>();
        for (String w : s.words) lengths.merge(w.length(), 1, Integer::sum);
        System.out.println(lengths);

        List<String> lines = wrap(TEXT, 36);
        for (int i = 0; i < lines.size(); i++) {
            String line = lines.get(i);
            System.out.println("|" + (i < lines.size() - 1 ? justify(line, 36) : line) + "|");
        }
        System.out.println(capitalize("the well-known tale of two cities"));
        System.out.println(replaceWords("It was the best, it WAS the worst.",
            Map.of("it", "that", "best", "very best", "worst", "end")));
        TextStatistics empty = new TextStatistics("");
        System.out.println(empty.words + " " + empty.mostFrequent(3) + " " + empty.sentences + " " + wrap("  ", 10));
    }
}
