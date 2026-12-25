// style: class
import java.util.*;
import java.util.function.Consumer;

public class PermutationsCombinations {
    // Changes the array to the next arrangement in sorted order; false after the last one.
    static boolean next(int[] a) {
        int i = a.length - 2;
        while (i >= 0 && a[i] >= a[i + 1]) i--;
        if (i < 0) return false;
        int j = a.length - 1;
        while (a[j] <= a[i]) j--;
        swap(a, i, j);
        for (int l = i + 1, r = a.length - 1; l < r; l++, r--) swap(a, l, r);
        return true;
    }

    static void swap(int[] a, int i, int j) {
        int t = a[i];
        a[i] = a[j];
        a[j] = t;
    }

    // Heap's algorithm: only one swap between two arrangements
    static void heaps(char[] a, int n, Consumer<String> out) {
        if (n == 1) {
            out.accept(new String(a));
            return;
        }
        for (int i = 0; i < n; i++) {
            heaps(a, n - 1, out);
            int j = n % 2 == 0 ? i : 0;
            char t = a[j];
            a[j] = a[n - 1];
            a[n - 1] = t;
        }
    }

    static void combinations(int n, int k, int from, Deque<Integer> chosen, List<List<Integer>> out) {
        if (chosen.size() == k) {
            out.add(new ArrayList<>(chosen));
            return;
        }
        for (int i = from; i <= n - (k - chosen.size()) + 1; i++) {
            chosen.addLast(i);
            combinations(n, k, i + 1, chosen, out);
            chosen.removeLast();
        }
    }

    static List<String> subsets(String s) {
        List<String> result = new ArrayList<>();
        for (int mask = 0; mask < 1 << s.length(); mask++) {
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < s.length(); i++) if ((mask >> i & 1) == 1) sb.append(s.charAt(i));
            result.add(sb.toString());
        }
        return result;
    }

    static void brackets(String prefix, int open, int close, List<String> out) {
        if (open == 0 && close == 0) {
            out.add(prefix);
            return;
        }
        if (open > 0) brackets(prefix + "(", open - 1, close, out);
        if (close > open) brackets(prefix + ")", open, close - 1, out);
    }

    static int partitions(int n, int largest, String prefix, List<String> out) {
        if (n == 0) {
            if (out != null) out.add(prefix.trim());
            return 1;
        }
        int count = 0;
        for (int part = Math.min(n, largest); part > 0; part--) count += partitions(n - part, part, prefix + part + " ", out);
        return count;
    }

    static void sums(int[] numbers, int left, int from, List<Integer> chosen, List<List<Integer>> out) {
        if (left == 0) out.add(List.copyOf(chosen));
        for (int i = from; i < numbers.length && numbers[i] <= left; i++) {
            chosen.add(numbers[i]);
            sums(numbers, left - numbers[i], i, chosen, out);
            chosen.remove(chosen.size() - 1);
        }
    }

    static long choose(int n, int k) {
        long result = 1;
        for (int i = 1; i <= Math.min(k, n - k); i++) result = result * (n - i + 1) / i;
        return result;
    }

    // The arrangement with a given number, without going through the ones before it
    static String arrangement(String letters, int index) {
        List<Character> left = new ArrayList<>();
        int count = 1;
        for (int i = 0; i < letters.length(); i++) {
            left.add(letters.charAt(i));
            count *= i + 1;
        }
        StringBuilder sb = new StringBuilder();
        while (!left.isEmpty()) {
            count /= left.size();
            sb.append(left.remove(index / count));
            index %= count;
        }
        return sb.toString();
    }

    static List<String> phoneWords(String digits) {
        String[] keys = {"", "", "abc", "def", "ghi", "jkl", "mno", "pqrs", "tuv", "wxyz"};
        List<String> words = new ArrayList<>(List.of(""));
        for (char d : digits.toCharArray()) {
            List<String> longer = new ArrayList<>();
            for (String w : words) for (char c : keys[d - '0'].toCharArray()) longer.add(w + c);
            words = longer;
        }
        return words;
    }

    public static void main(String[] args) {
        int[] a = {1, 2, 2, 3};
        int count = 0;
        do {
            count++;
            StringBuilder sb = new StringBuilder();
            for (int x : a) sb.append(x);
            System.out.print(sb + " ");
        } while (next(a));
        System.out.println(count);
        int[] b = {1, 2, 3, 4, 5, 6, 7, 8};
        count = 1;
        while (next(b)) count++;
        System.out.println(count + " " + Arrays.toString(b));

        List<String> all = new ArrayList<>();
        heaps("abc".toCharArray(), 3, all::add);
        System.out.println(all);
        Set<String> distinct = new TreeSet<>();
        heaps("noon".toCharArray(), 4, distinct::add);
        System.out.println(distinct);

        List<List<Integer>> combinations = new ArrayList<>();
        combinations(5, 3, 1, new ArrayDeque<>(), combinations);
        System.out.println(combinations.size() + " " + combinations + " " + choose(5, 3) + " " + choose(60, 30) + " "
            + choose(7, 0));
        System.out.println(subsets("abc") + " " + subsets("").size());

        List<String> brackets = new ArrayList<>();
        brackets("", 3, 3, brackets);
        System.out.println(brackets);
        List<String> partitions = new ArrayList<>();
        System.out.println(partitions(5, 5, "", partitions) + " " + partitions + " " + partitions(30, 30, "", null));
        List<List<Integer>> sums = new ArrayList<>();
        sums(new int[] {2, 3, 5}, 8, 0, new ArrayList<>(), sums);
        System.out.println(sums);

        System.out.println(arrangement("abcd", 0) + " " + arrangement("abcd", 23) + " " + arrangement("0123456789", 999_999));
        System.out.println(phoneWords("23") + " " + phoneWords("7999").size());
        StringBuilder gray = new StringBuilder();
        for (int i = 0; i < 8; i++) {
            String bits = Integer.toBinaryString(i ^ i >> 1);
            gray.append("0".repeat(3 - bits.length())).append(bits).append(' ');
        }
        System.out.println(gray.toString().trim());
    }
}
