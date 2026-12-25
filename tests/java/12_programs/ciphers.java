// style: top-level
import java.util.*;

String caesar(String text, int shift) {
    StringBuilder sb = new StringBuilder();
    for (char c : text.toCharArray()) {
        if (c >= 'a' && c <= 'z') sb.append((char) ('a' + Math.floorMod(c - 'a' + shift, 26)));
        else if (c >= 'A' && c <= 'Z') sb.append((char) ('A' + Math.floorMod(c - 'A' + shift, 26)));
        else sb.append(c);
    }
    return sb.toString();
}

String vigenere(String text, String key, boolean encode) {
    char[] result = text.toCharArray();
    int k = 0;
    for (int i = 0; i < result.length; i++) {
        if (!Character.isLetter(result[i])) continue;
        int shift = Character.toLowerCase(key.charAt(k++ % key.length())) - 'a';
        result[i] = caesar("" + result[i], encode ? shift : -shift).charAt(0);
    }
    return new String(result);
}

String atbash(String text) {
    char[] result = text.toCharArray();
    for (int i = 0; i < result.length; i++) {
        char c = result[i];
        if (Character.isLowerCase(c)) result[i] = (char) ('a' + 'z' - c);
        if (Character.isUpperCase(c)) result[i] = (char) ('A' + 'Z' - c);
    }
    return String.valueOf(result);
}

// Writes the text in a zigzag over the rails and reads it rail by rail.
int[] railOrder(int length, int rails) {
    int[] order = new int[length];
    int n = 0;
    for (int rail = 0; rail < rails; rail++) {
        int at = 0;
        int step = 1;
        for (int i = 0; i < length; i++) {
            if (at == rail) order[n++] = i;
            if (rails > 1) {
                if (at + step < 0 || at + step >= rails) step = -step;
                at += step;
            }
        }
    }
    return order;
}

String railFence(String text, int rails, boolean encode) {
    int[] order = railOrder(text.length(), rails);
    char[] result = new char[text.length()];
    for (int i = 0; i < order.length; i++) {
        if (encode) result[i] = text.charAt(order[i]);
        else result[order[i]] = text.charAt(i);
    }
    return new String(result);
}

String xorHex(String text, String key) {
    StringBuilder sb = new StringBuilder();
    for (int i = 0; i < text.length(); i++) sb.append(String.format("%02x", text.charAt(i) ^ key.charAt(i % key.length())));
    return sb.toString();
}

String fromXorHex(String hex, String key) {
    StringBuilder sb = new StringBuilder();
    for (int i = 0; i < hex.length(); i += 2) {
        sb.append((char) (Integer.parseInt(hex.substring(i, i + 2), 16) ^ key.charAt(i / 2 % key.length())));
    }
    return sb.toString();
}

// The key square of Playfair without j
char[][] square(String key) {
    boolean[] used = new boolean[26];
    used['j' - 'a'] = true;
    char[][] square = new char[5][5];
    int n = 0;
    for (char c : (key + "abcdefghijklmnopqrstuvwxyz").toCharArray()) {
        if (c < 'a' || c > 'z' || used[c - 'a']) continue;
        used[c - 'a'] = true;
        square[n / 5][n++ % 5] = c;
    }
    return square;
}

String playfair(String text, char[][] square, int direction) {
    StringBuilder pairs = new StringBuilder();
    for (char c : text.toLowerCase().replace('j', 'i').toCharArray()) {
        if (!Character.isLetter(c)) continue;
        if (pairs.length() % 2 == 1 && pairs.charAt(pairs.length() - 1) == c) pairs.append('x');
        pairs.append(c);
    }
    if (pairs.length() % 2 == 1) pairs.append('x');
    Map<Character, int[]> places = new HashMap<>();
    for (int r = 0; r < 5; r++) for (int c = 0; c < 5; c++) places.put(square[r][c], new int[] {r, c});
    StringBuilder out = new StringBuilder();
    for (int i = 0; i < pairs.length(); i += 2) {
        int[] a = places.get(pairs.charAt(i));
        int[] b = places.get(pairs.charAt(i + 1));
        if (a[0] == b[0]) {
            out.append(square[a[0]][(a[1] + direction + 5) % 5]).append(square[b[0]][(b[1] + direction + 5) % 5]);
        } else if (a[1] == b[1]) {
            out.append(square[(a[0] + direction + 5) % 5][a[1]]).append(square[(b[0] + direction + 5) % 5][b[1]]);
        } else {
            out.append(square[a[0]][b[1]]).append(square[b[0]][a[1]]);
        }
    }
    return out.toString();
}

// Finds the shift for which the letters look most like English.
int crack(String text) {
    double[] usual = {8.2, 1.5, 2.8, 4.3, 12.7, 2.2, 2.0, 6.1, 7.0, 0.2, 0.8, 4.0, 2.4,
        6.7, 7.5, 1.9, 0.1, 6.0, 6.3, 9.1, 2.8, 1.0, 2.4, 0.2, 2.0, 0.1};
    int best = 0;
    double bestScore = -1;
    for (int shift = 0; shift < 26; shift++) {
        double score = 0;
        for (char c : caesar(text, -shift).toLowerCase().toCharArray()) if (Character.isLetter(c)) score += usual[c - 'a'];
        if (score > bestScore) {
            bestScore = score;
            best = shift;
        }
    }
    return best;
}

String morse(String text) {
    String[] codes = {".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--",
        "-.", "---", ".--.", "--.-", ".-.", "...", "-", "..-", "...-", ".--", "-..-", "-.--", "--.."};
    StringJoiner joiner = new StringJoiner(" ");
    for (char c : text.toUpperCase().toCharArray()) joiner.add(c == ' ' ? "/" : codes[c - 'A']);
    return joiner.toString();
}

void main() {
    String text = "Attack at Dawn, xyz!";
    for (int shift : new int[] {3, 13, 26, -1, 29}) {
        String secret = caesar(text, shift);
        System.out.println("caesar " + shift + ": " + secret + " " + caesar(secret, -shift).equals(text));
    }
    String secret = vigenere(text, "Lemon", true);
    System.out.println("vigenere: " + secret + " > " + vigenere(secret, "Lemon", false));
    System.out.println("atbash: " + atbash(text) + " " + atbash(atbash(text)).equals(text));
    for (int rails = 1; rails <= 4; rails++) {
        String fence = railFence("WEAREDISCOVERED", rails, true);
        System.out.println("rails " + rails + ": " + fence + " " + railFence(fence, rails, false));
    }
    String hex = xorHex("secret", "key");
    System.out.println("xor: " + hex + " " + fromXorHex(hex, "key"));
    char[][] square = square("playfairexample");
    StringBuilder sb = new StringBuilder();
    for (char[] row : square) sb.append(row).append(' ');
    System.out.println("square: " + sb.toString().trim());
    String fair = playfair("Hide the gold in the tree stump", square, 1);
    System.out.println("playfair: " + fair + " " + playfair(fair, square, -1));
    String longer = "The quick brown fox jumps over the lazy dog and then the dog sleeps";
    System.out.println("crack: " + crack(caesar(longer, 7)) + " " + crack(caesar(longer, 24)) + " " + crack(longer));
    System.out.println("morse: " + morse("sos we sink"));
}
