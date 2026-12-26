// style: class
import java.util.*;

// Finding and copying short pieces of text: repeating patterns, matches at both ends, and characters
// that are not ASCII.
class Main {
    static final String[] LETTERS = {"a", "b", "é", "漢", "x"};

    static String text(Random random, int length, int letters) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < length; i++) out.append(LETTERS[random.nextInt(letters)]);
        return out.toString();
    }

    public static void main(String[] args) {
        Random random = new Random(5);
        long hash = 7;
        for (int round = 0; round < 40000; round++) {
            int letters = 1 + round % 5;
            String all = text(random, random.nextInt(60), letters);
            String part = text(random, random.nextInt(round % 3 == 0 ? 20 : 4), letters);
            int from = random.nextInt(70) - 5;
            StringBuilder builder = new StringBuilder(all);
            hash = hash * 31 + all.indexOf(part);
            hash = hash * 31 + all.indexOf(part, from);
            hash = hash * 31 + all.lastIndexOf(part, from);
            hash = hash * 31 + builder.indexOf(part);
            hash = hash * 31 + builder.indexOf(part, from);
            hash = hash * 31 + (all.contains(part) ? 1 : 0);
            hash = hash * 31 + all.replace(part, "-").hashCode();
            int a = random.nextInt(all.length() + 1), b = a + random.nextInt(all.length() - a + 1);
            hash = hash * 31 + all.substring(a, b).hashCode();
            hash = hash * 31 + builder.insert(a, part).append(all, a, b).toString().hashCode();
            if (round % 4000 == 0) System.out.println(all + "|" + part + "|" + all.indexOf(part) + "|" + hash);
        }
        System.out.println(hash);
        String copies = "";
        for (int n = 0; n < 40; n++) {
            String piece = "0123456789abcdefghijklmnopqrstuvwxyzABCD".substring(40 - n);
            StringBuilder one = new StringBuilder(1).append('<').append(piece).append('>');
            copies += one.length() + ":" + one + ("[" + piece + "]").substring(1, n + 1).equals(piece) + " ";
        }
        System.out.println(copies);
    }
}
