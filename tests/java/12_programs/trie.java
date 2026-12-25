// style: class
import java.util.*;
import java.util.function.BiConsumer;

public class Trie {
    private static class Node {
        final Map<Character, Node> children = new TreeMap<>();
        int count = 0;
        int below = 0;
    }

    private final Node root = new Node();
    private int size = 0;

    public void add(String word) {
        Node n = root;
        n.below++;
        for (char c : word.toCharArray()) {
            n = n.children.computeIfAbsent(c, k -> new Node());
            n.below++;
        }
        if (n.count++ == 0) size++;
    }

    private Node find(String prefix) {
        Node n = root;
        for (int i = 0; n != null && i < prefix.length(); i++) n = n.children.get(prefix.charAt(i));
        return n;
    }

    public boolean contains(String word) {
        Node n = find(word);
        return n != null && n.count > 0;
    }

    public int countWithPrefix(String prefix) {
        Node n = find(prefix);
        return n == null ? 0 : n.below;
    }

    public boolean remove(String word) {
        if (!contains(word)) return false;
        Node n = root;
        n.below--;
        for (char c : word.toCharArray()) {
            Node child = n.children.get(c);
            if (--child.below == 0) {
                n.children.remove(c);
                size--;
                return true;
            }
            n = child;
        }
        if (--n.count == 0) size--;
        return true;
    }

    public void forEach(BiConsumer<String, Integer> action) { walk(root, new StringBuilder(), action); }

    private static void walk(Node n, StringBuilder path, BiConsumer<String, Integer> action) {
        if (n.count > 0) action.accept(path.toString(), n.count);
        for (Map.Entry<Character, Node> e : n.children.entrySet()) {
            path.append(e.getKey());
            walk(e.getValue(), path, action);
            path.setLength(path.length() - 1);
        }
    }

    public List<String> complete(String prefix, int limit) {
        List<String> found = new ArrayList<>();
        Node n = find(prefix);
        if (n != null) {
            walk(n, new StringBuilder(prefix), (word, count) -> {
                if (found.size() < limit) found.add(word);
            });
        }
        return found;
    }

    // Words that fit a pattern in which ? stands for any letter
    public List<String> match(String pattern) {
        List<String> found = new ArrayList<>();
        match(root, pattern, 0, "", found);
        return found;
    }

    private void match(Node n, String pattern, int at, String path, List<String> found) {
        if (at == pattern.length()) {
            if (n.count > 0) found.add(path);
            return;
        }
        char wanted = pattern.charAt(at);
        n.children.forEach((c, child) -> {
            if (wanted == '?' || wanted == c) match(child, pattern, at + 1, path + c, found);
        });
    }

    // Words that differ from the given one by a few changes
    public Map<String, Integer> similar(String word, int limit) {
        Map<String, Integer> found = new TreeMap<>();
        int[] row = new int[word.length() + 1];
        for (int i = 0; i < row.length; i++) row[i] = i;
        similar(root, "", word, row, limit, found);
        return found;
    }

    private void similar(Node n, String path, String word, int[] row, int limit, Map<String, Integer> found) {
        if (n.count > 0 && row[word.length()] <= limit) found.put(path, row[word.length()]);
        for (Map.Entry<Character, Node> e : n.children.entrySet()) {
            int[] next = new int[row.length];
            next[0] = row[0] + 1;
            int smallest = next[0];
            for (int i = 1; i < row.length; i++) {
                int change = row[i - 1] + (word.charAt(i - 1) == e.getKey() ? 0 : 1);
                next[i] = Math.min(change, 1 + Math.min(next[i - 1], row[i]));
                smallest = Math.min(smallest, next[i]);
            }
            if (smallest <= limit) similar(e.getValue(), path + e.getKey(), word, next, limit, found);
        }
    }

    public String longestCommonPrefix() {
        StringBuilder sb = new StringBuilder();
        Node n = root;
        while (n.count == 0 && n.children.size() == 1) {
            Map.Entry<Character, Node> only = n.children.entrySet().iterator().next();
            sb.append(only.getKey().charValue());
            n = only.getValue();
        }
        return sb.toString();
    }

    private int nodes(Node n) {
        int total = 1;
        for (Node child : n.children.values()) total += nodes(child);
        return total;
    }

    public static void main(String[] args) {
        Trie trie = new Trie();
        String text = "car card care careful cat dog do door doing car cart careless the then there their do";
        for (String w : text.split(" ")) trie.add(w);
        System.out.println(trie.size + " words, " + trie.nodes(trie.root) + " nodes");
        StringBuilder sb = new StringBuilder();
        trie.forEach((word, count) -> sb.append(word).append(count > 1 ? "x" + count : "").append(' '));
        System.out.println(sb.toString().trim());
        System.out.println(trie.contains("care") + " " + trie.contains("ca") + " " + trie.contains("") + " "
            + trie.contains("cards"));
        System.out.println(trie.countWithPrefix("car") + " " + trie.countWithPrefix("do") + " " + trie.countWithPrefix("x") + " "
            + trie.countWithPrefix(""));
        System.out.println(trie.complete("car", 3) + " " + trie.complete("the", 10) + " " + trie.complete("zoo", 5));
        System.out.println(trie.match("ca?") + " " + trie.match("??") + " " + trie.match("t?e?") + " " + trie.match("???????"));
        System.out.println(trie.similar("cat", 1) + " " + trie.similar("their", 2));

        System.out.println(trie.remove("car") + " " + trie.contains("car") + " " + trie.remove("car") + " "
            + trie.contains("car") + " " + trie.remove("car") + " " + trie.contains("card"));
        System.out.println(trie.remove("careful") + " " + trie.remove("careless") + " " + trie.complete("care", 9) + " "
            + trie.size + " " + trie.nodes(trie.root));

        Trie flowers = new Trie();
        for (String w : new String[] {"flower", "flow", "flight"}) flowers.add(w);
        System.out.println("[" + flowers.longestCommonPrefix() + "] [" + trie.longestCommonPrefix() + "] ["
            + new Trie().longestCommonPrefix() + "]");
        flowers.add("");
        System.out.println(flowers.contains("") + " " + flowers.complete("", 2) + " " + flowers.size);

        // The largest xor of two numbers, digit by digit from the top
        int[] numbers = {3, 10, 5, 25, 2, 8, 1023, 77};
        int[][] next = new int[numbers.length * 12][2];
        int used = 1;
        int best = 0;
        for (int x : numbers) {
            int at = 0;
            for (int bit = 10; bit >= 0; bit--) {
                int b = x >> bit & 1;
                if (next[at][b] == 0) next[at][b] = used++;
                at = next[at][b];
            }
            int value = 0;
            at = 0;
            for (int bit = 10; bit >= 0; bit--) {
                int b = x >> bit & 1;
                boolean other = next[at][1 - b] != 0;
                if (other) value |= 1 << bit;
                at = next[at][other ? 1 - b : b];
            }
            best = Math.max(best, value);
        }
        System.out.println(best + " " + used);
    }
}
