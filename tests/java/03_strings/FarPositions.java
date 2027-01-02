// style: class
import java.util.*;

// Characters at far places of long texts that are not ASCII.
public class FarPositions {
    static final String WORDS = "größe äé π €uro 漢字 straße plain ascii text that goes on for a while ";

    static String text(Random r, int length, int rare) {
        StringBuilder b = new StringBuilder();
        while (b.length() < length) b.append(r.nextInt(rare) == 0 ? WORDS.charAt(r.nextInt(WORDS.length())) : (char) ('a' + r.nextInt(26)));
        return b.toString();
    }

    public static void main(String[] args) {
        Random r = new Random(3);
        for (int length : new int[]{1, 63, 64, 65, 127, 128, 256, 257, 300, 511, 512, 513, 1000, 1024, 4096, 20000}) {
            for (int rare : new int[]{1, 2, 50, 3000}) {
                String s = text(r, length, rare);
                char[] all = s.toCharArray();
                long hash = 0;
                for (int k = 0; k < 400; k++) {
                    int i = r.nextInt(length), j = i + r.nextInt(length - i + 1);
                    if (s.charAt(i) != all[i]) System.out.println("wrong at " + i);
                    if (!s.substring(i, j).equals(new String(all, i, j - i))) System.out.println("wrong part at " + i);
                    hash = hash * 31 + s.charAt(length - 1 - i) + s.indexOf(all[i], i / 2) + s.lastIndexOf(all[i], j);
                    for (int q = i; q < j && q < i + 5; q++) hash = hash * 31 + s.charAt(q);
                }
                for (int i = 0, j = length - 1; i < j; i++, j--) hash = hash * 7 + s.charAt(i) - s.charAt(j);
                System.out.println(length + " " + rare + " " + hash + " " + s.charAt(length - 1) + s.charAt(0));
            }
        }
        // A text that is part of the program.
        String fixed = "ä0123456789012345678901234567890123456789012345678901234567890123456789é0123456789012345678901234567890123456789012345678901234567890123456789"
            + "漢0123456789012345678901234567890123456789012345678901234567890123456789ß0123456789012345678901234567890123456789012345678901234567890123456789ö"
            + "漢0123456789012345678901234567890123456789012345678901234567890123456789ß0123456789012345678901234567890123456789012345678901234567890123456789ö";
        System.out.println(fixed.length() + " " + fixed.charAt(fixed.length() - 1) + fixed.charAt(142) + fixed.charAt(71) + fixed.charAt(0) + fixed.charAt(285) + fixed.charAt(300));

        // The same for builders, which also change.
        for (int length : new int[]{1, 10, 300, 3000}) {
            for (int rare : new int[]{1, 3, 200}) {
                StringBuilder b = new StringBuilder(text(r, length, rare)), copy = new StringBuilder();
                List<Character> all = new ArrayList<>();
                for (char c : b.toString().toCharArray()) all.add(c);
                long hash = 0;
                for (int k = 0; k < 300; k++) {
                    int i = r.nextInt(all.size());
                    char c = r.nextInt(3) == 0 ? WORDS.charAt(r.nextInt(WORDS.length())) : (char) ('a' + r.nextInt(26));
                    switch (r.nextInt(9)) {
                        case 0 -> { b.setCharAt(i, c); all.set(i, c); }
                        case 1 -> { b.insert(i, c); all.add(i, c); }
                        case 2 -> { if (all.size() > 1) { b.deleteCharAt(i); all.remove(i); } }
                        case 3 -> { b.append(c); all.add(c); }
                        case 4 -> { if (k % 5 == 0) { b.reverse(); Collections.reverse(all); } }
                        case 5 -> { if (k % 20 == 0) { b.setLength(i + 1); all.subList(i + 1, all.size()).clear(); } }
                        case 6 -> { int j = Math.min(all.size(), i + 5); b.replace(i, j, "é" + c); all.subList(i, j).clear(); all.addAll(i, List.of('é', c)); }
                        case 7 -> { for (int q = i; q < Math.min(all.size(), i + 9); q++) { b.setCharAt(q, (char) (b.charAt(q) ^ 1)); all.set(q, (char) (all.get(q) ^ 1)); } }
                        default -> { for (int q = Math.min(all.size(), i + 9) - 1; q >= i; q--) hash = hash * 31 + b.charAt(q); }
                    }
                    if (b.length() != all.size()) System.out.println("wrong length " + b.length());
                    for (int q = 0; q < 4; q++) { int j = r.nextInt(all.size()); if (b.charAt(j) != all.get(j)) System.out.println("wrong at " + j); }
                    hash = hash * 31 + b.indexOf("a", i) + b.substring(i).length();
                }
                for (char c : all) copy.append(c);
                System.out.println(length + " " + rare + " " + hash + " " + b.toString().equals(copy.toString()) + " " + b.toString().hashCode() + " " + b.chars().sum());
            }
        }
        StringBuilder cut = new StringBuilder("plain text that is long");
        cut.insert(20, "xy");
        cut.setLength(5);
        cut.append("äö").append(cut);
        System.out.println(cut + " " + cut.charAt(5) + cut.charAt(8) + cut.charAt(13) + " " + cut.substring(4, 7));
        for (String s : new String[]{"ab", "äb", ""}) {
            StringBuilder b = new StringBuilder(s);
            for (int i : new int[]{-1, 0, 1, 2}) {
                try { System.out.println(b.charAt(i)); } catch (IndexOutOfBoundsException e) { System.out.println("outside " + i); }
                try { b.setCharAt(i, 'z'); System.out.println(b); } catch (IndexOutOfBoundsException e) { System.out.println("outside " + i); }
            }
        }
        System.out.println("häuser".chars().filter(c -> c > 127).count() + " " + "abc".chars().boxed().toList() + " " + "".chars().count() + " " + "banana".chars().distinct().count() + " " + "xyz".chars().parallel().sum());
    }
}
