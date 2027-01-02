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
        System.out.println("next");
    }
}
