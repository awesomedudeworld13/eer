// style: class
import java.util.*;

public class HuffmanCoding {
    static abstract class Node implements Comparable<Node> {
        final int weight;
        final int order;

        Node(int weight, int order) {
            this.weight = weight;
            this.order = order;
        }

        abstract void codes(String prefix, Map<Character, String> out);

        // Two nodes never have the same order, so that the tree does not depend on the queue.
        @Override
        public int compareTo(Node o) { return weight != o.weight ? weight - o.weight : order - o.order; }
    }

    static class Leaf extends Node {
        final char symbol;

        Leaf(char symbol, int weight) {
            super(weight, symbol);
            this.symbol = symbol;
        }

        @Override
        void codes(String prefix, Map<Character, String> out) { out.put(symbol, prefix.isEmpty() ? "0" : prefix); }

        @Override
        public String toString() { return "" + symbol; }
    }

    static class Inner extends Node {
        final Node left;
        final Node right;

        Inner(Node left, Node right, int order) {
            super(left.weight + right.weight, order);
            this.left = left;
            this.right = right;
        }

        @Override
        void codes(String prefix, Map<Character, String> out) {
            left.codes(prefix + "0", out);
            right.codes(prefix + "1", out);
        }

        @Override
        public String toString() { return "(" + left + right + ")"; }
    }

    static Node build(String text) {
        int[] counts = new int[128];
        for (char c : text.toCharArray()) counts[c]++;
        PriorityQueue<Node> queue = new PriorityQueue<>();
        for (char c = 0; c < counts.length; c++) if (counts[c] > 0) queue.add(new Leaf(c, counts[c]));
        if (queue.isEmpty()) throw new IllegalArgumentException("nothing to encode");
        int order = counts.length;
        while (queue.size() > 1) queue.add(new Inner(queue.poll(), queue.poll(), order++));
        return queue.poll();
    }

    static String encode(String text, Map<Character, String> codes) {
        StringBuilder bits = new StringBuilder();
        for (int i = 0; i < text.length(); i++) bits.append(codes.get(text.charAt(i)));
        return bits.toString();
    }

    static String decode(String bits, Node root) {
        StringBuilder text = new StringBuilder();
        Node n = root;
        for (char bit : bits.toCharArray()) {
            if (n instanceof Inner i) n = bit == '0' ? i.left : i.right;
            if (n instanceof Leaf l) {
                text.append(l.symbol);
                n = root;
            }
        }
        return text.toString();
    }

    // Eight bits per byte. The first byte says how many bits of the last one count.
    static byte[] pack(String bits) {
        byte[] bytes = new byte[1 + (bits.length() + 7) / 8];
        bytes[0] = (byte) (bits.length() % 8);
        for (int i = 0; i < bits.length(); i++) if (bits.charAt(i) == '1') bytes[1 + i / 8] |= 1 << 7 - i % 8;
        return bytes;
    }

    static String unpack(byte[] bytes) {
        StringBuilder sb = new StringBuilder();
        for (int i = 1; i < bytes.length; i++) {
            int used = i == bytes.length - 1 && bytes[0] > 0 ? bytes[0] : 8;
            for (int b = 7; b > 7 - used; b--) sb.append(bytes[i] >> b & 1);
        }
        return sb.toString();
    }

    static List<Integer> lzw(String text) {
        Map<String, Integer> table = new HashMap<>();
        for (char c = 0; c < 128; c++) table.put("" + c, (int) c);
        List<Integer> out = new ArrayList<>();
        String known = "";
        for (char c : text.toCharArray()) {
            if (table.containsKey(known + c)) {
                known += c;
                continue;
            }
            out.add(table.get(known));
            table.put(known + c, table.size());
            known = "" + c;
        }
        if (!known.isEmpty()) out.add(table.get(known));
        return out;
    }

    static String fromLzw(List<Integer> codes) {
        List<String> table = new ArrayList<>();
        for (char c = 0; c < 128; c++) table.add(String.valueOf(c));
        String last = table.get(codes.get(0));
        StringBuilder out = new StringBuilder(last);
        for (int code : codes.subList(1, codes.size())) {
            String entry = code < table.size() ? table.get(code) : last + last.charAt(0);
            out.append(entry);
            table.add(last + entry.charAt(0));
            last = entry;
        }
        return out.toString();
    }

    public static void main(String[] args) {
        String[] texts = {"abracadabra", "aaaa", "mississippi river", "she sells sea shells by the sea shore"};
        for (String text : texts) {
            Node tree = build(text);
            Map<Character, String> codes = new TreeMap<>();
            tree.codes("", codes);
            String bits = encode(text, codes);
            byte[] packed = pack(bits);
            System.out.println(text + ": " + tree);
            System.out.println("  " + codes);
            System.out.println("  " + bits.length() + " of " + 8 * text.length() + " bits, " + (bits.length() <= 40 ? bits : "")
                + " " + Arrays.toString(packed));
            System.out.println("  " + unpack(packed).equals(bits) + " " + decode(bits, tree).equals(text));

            double entropy = 0;
            int cost = 0;
            for (Map.Entry<Character, String> e : codes.entrySet()) {
                int count = text.length() - text.replace("" + e.getKey(), "").length();
                double share = (double) count / text.length();
                entropy -= share * Math.log(share) / Math.log(2);
                cost += count * e.getValue().length();
            }
            System.out.printf("  entropy %.4f, average length %.4f%n", entropy + 0.0, (double) cost / text.length());
        }
        try {
            build("");
        } catch (IllegalArgumentException e) {
            System.out.println(e.getMessage());
        }
        for (String text : new String[] {"tobeornottobeortobeornot", "aaaaaaa", "x"}) {
            List<Integer> packed = lzw(text);
            System.out.println(packed + " " + fromLzw(packed).equals(text));
        }
    }
}
