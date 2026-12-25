// style: top-level
import java.util.*;

// For every position the length of the longest start of the text that also ends there
int[] borders(String s) {
    int[] border = new int[s.length()];
    for (int i = 1, k = 0; i < s.length(); i++) {
        while (k > 0 && s.charAt(i) != s.charAt(k)) k = border[k - 1];
        if (s.charAt(i) == s.charAt(k)) k++;
        border[i] = k;
    }
    return border;
}

// Knuth, Morris and Pratt: never goes back in the text
List<Integer> findAll(String text, String word) {
    List<Integer> found = new ArrayList<>();
    int[] border = borders(word);
    int k = 0;
    for (int i = 0; i < text.length(); i++) {
        while (k > 0 && text.charAt(i) != word.charAt(k)) k = border[k - 1];
        if (text.charAt(i) == word.charAt(k)) k++;
        if (k == word.length()) {
            found.add(i - k + 1);
            k = border[k - 1];
        }
    }
    return found;
}

// Rabin and Karp: compares a number for each window first
List<Integer> findByHash(String text, String word) {
    final long prime = 1_000_000_007;
    List<Integer> found = new ArrayList<>();
    int n = word.length();
    if (n > text.length()) return found;
    long wanted = 0, window = 0, highest = 1;
    for (int i = 0; i < n; i++) {
        wanted = (wanted * 256 + word.charAt(i)) % prime;
        window = (window * 256 + text.charAt(i)) % prime;
        if (i > 0) highest = highest * 256 % prime;
    }
    for (int i = 0; ; i++) {
        if (window == wanted && text.regionMatches(i, word, 0, n)) found.add(i);
        if (i + n >= text.length()) return found;
        window = ((window - text.charAt(i) * highest % prime + prime) * 256 + text.charAt(i + n)) % prime;
    }
}

int[] matchLengths(String s) {
    int[] z = new int[s.length()];
    for (int i = 1, left = 0, right = 0; i < s.length(); i++) {
        if (i < right) z[i] = Math.min(right - i, z[i - left]);
        while (i + z[i] < s.length() && s.charAt(z[i]) == s.charAt(i + z[i])) z[i]++;
        if (i + z[i] > right) {
            left = i;
            right = i + z[i];
        }
    }
    return z;
}

String longestPalindrome(String s) {
    int start = 0, end = 0;
    for (int center = 0; center < 2 * s.length(); center++) {
        int l = center / 2;
        int r = l + center % 2;
        while (l >= 0 && r < s.length() && s.charAt(l) == s.charAt(r)) {
            l--;
            r++;
        }
        if (r - l - 1 > end - start) {
            start = l + 1;
            end = r;
        }
    }
    return s.substring(start, end);
}

String longestRepeated(String s) {
    Integer[] order = new Integer[s.length()];
    for (int i = 0; i < order.length; i++) order[i] = i;
    Arrays.sort(order, (a, b) -> s.substring(a).compareTo(s.substring(b)));
    String best = "";
    for (int i = 1; i < order.length; i++) {
        int a = order[i - 1], b = order[i], n = 0;
        while (a + n < s.length() && b + n < s.length() && s.charAt(a + n) == s.charAt(b + n)) n++;
        if (n > best.length()) best = s.substring(a, a + n);
    }
    return best;
}

// ? stands for one letter and * for any number of them.
boolean matches(String text, String pattern) {
    int t = 0, p = 0, star = -1, mark = 0;
    while (t < text.length()) {
        if (p < pattern.length() && (pattern.charAt(p) == '?' || pattern.charAt(p) == text.charAt(t))) {
            t++;
            p++;
        } else if (p < pattern.length() && pattern.charAt(p) == '*') {
            star = p++;
            mark = t;
        } else if (star >= 0) {
            p = star + 1;
            t = ++mark;
        } else {
            return false;
        }
    }
    while (p < pattern.length() && pattern.charAt(p) == '*') p++;
    return p == pattern.length();
}

int longestWithoutRepeat(String s) {
    int[] last = new int[128];
    int best = 0;
    for (int i = 0, start = 0; i < s.length(); i++) {
        start = Math.max(start, last[s.charAt(i)]);
        best = Math.max(best, i - start + 1);
        last[s.charAt(i)] = i + 1;
    }
    return best;
}

// The shortest part of the text that has all the letters
String smallestWindow(String text, String letters) {
    int[] need = new int[128];
    for (char c : letters.toCharArray()) need[c]++;
    int missing = letters.length();
    int bestStart = 0;
    int bestLength = Integer.MAX_VALUE;
    for (int start = 0, end = 0; end < text.length(); end++) {
        if (need[text.charAt(end)]-- > 0) missing--;
        while (missing == 0) {
            if (end - start + 1 < bestLength) {
                bestStart = start;
                bestLength = end - start + 1;
            }
            if (++need[text.charAt(start++)] > 0) missing++;
        }
    }
    return bestLength == Integer.MAX_VALUE ? "none" : text.substring(bestStart, bestStart + bestLength);
}

int compareVersions(String a, String b) {
    StringTokenizer x = new StringTokenizer(a, ".");
    StringTokenizer y = new StringTokenizer(b, ".");
    while (x.hasMoreTokens() || y.hasMoreTokens()) {
        int i = x.hasMoreTokens() ? Integer.parseInt(x.nextToken()) : 0;
        int j = y.hasMoreTokens() ? Integer.parseInt(y.nextToken()) : 0;
        if (i != j) return Integer.compare(i, j);
    }
    return 0;
}

String expand(String packed) {
    StringBuilder sb = new StringBuilder();
    int count = 0;
    for (char c : packed.toCharArray()) {
        if (Character.isDigit(c)) {
            count = count * 10 + Character.getNumericValue(c);
        } else {
            sb.append(String.valueOf(c).repeat(Math.max(1, count)));
            count = 0;
        }
    }
    return sb.toString();
}

// Unfolds 2[ab3[c]] to abcccabccc.
String unfold(String s) {
    Deque<StringBuilder> texts = new ArrayDeque<>();
    Deque<Integer> counts = new ArrayDeque<>();
    texts.push(new StringBuilder());
    int count = 0;
    for (char c : s.toCharArray()) {
        switch (c) {
            case '[' -> {
                counts.push(count);
                texts.push(new StringBuilder());
                count = 0;
            }
            case ']' -> {
                String inner = texts.pop().toString().repeat(counts.pop());
                texts.peek().append(inner);
            }
            default -> {
                if (Character.isDigit(c)) count = 10 * count + c - '0';
                else texts.peek().append(c);
            }
        }
    }
    return texts.pop().toString();
}

void main() {
    System.out.println(Arrays.toString(borders("ababaca")) + " " + Arrays.toString(borders("aaaa")));
    String text = "abracadabra abracadabra";
    for (String word : new String[] {"abra", "a", "cad", "raa", "abracadabra abracadabra", "bra a"}) {
        List<Integer> found = findAll(text, word);
        System.out.println(word + " " + found + " " + found.equals(findByHash(text, word)));
    }
    System.out.println(findAll("aaaaa", "aa") + " " + findByHash("ab", "abc") + " " + findAll("ab", "abc"));
    System.out.println(Arrays.toString(matchLengths("aabxaabxcaabxaabxay")));
    String[] samples = {"forgeeksskeegfor", "babad", "x", "", "abacdfgdcaba"};
    for (String s : samples) System.out.print("[" + longestPalindrome(s) + "] ");
    System.out.println();
    System.out.println(longestRepeated("banana") + " [" + longestRepeated("to be or not to be") + "] ["
        + longestRepeated("abc") + "]");

    String[][] patterns = {{"readme.txt", "*.txt"}, {"readme.txt", "r?adme.*"}, {"abc", "a*b*c*d"}, {"", "*"}, {"", "?"},
        {"mississippi", "m*iss*pi"}, {"mississippi", "m*is?*ss*?i*pi"}, {"aaa", "aa"}, {"adceb", "*a*b"}};
    for (String[] p : patterns) System.out.print(p[0] + "~" + p[1] + " " + matches(p[0], p[1]) + "; ");
    System.out.println();
    System.out.println(longestWithoutRepeat("abcabcbb") + " " + longestWithoutRepeat("bbbb") + " " + longestWithoutRepeat("")
        + " " + longestWithoutRepeat("pwwkew") + " " + longestWithoutRepeat("tmmzuxt"));
    System.out.println(smallestWindow("ADOBECODEBANC", "ABC") + " " + smallestWindow("aa", "aab") + " "
        + smallestWindow("aabbcc", "cb"));

    List<String> versions = new ArrayList<>(List.of("1.10", "1.9.3", "2", "1.9", "1.0.0.1", "10.1", "1"));
    versions.sort(this::compareVersions);
    System.out.println(versions + " " + compareVersions("1.0", "1") + " " + compareVersions("01.2", "1.3"));
    System.out.println(expand("3a2bc10d") + " [" + expand("") + "] " + unfold("2[ab3[c]]d") + " " + unfold("10[x]") + " "
        + unfold("0[x]y"));
}
