// style: top-level
import java.util.*;

<T> Set<T> union(Set<T> a, Set<T> b) {
    Set<T> result = new TreeSet<>(a);
    result.addAll(b);
    return result;
}

<T> Set<T> common(Set<T> a, Set<T> b) {
    Set<T> result = new TreeSet<>(a);
    result.retainAll(b);
    return result;
}

<T> Set<T> without(Set<T> a, Set<T> b) {
    Set<T> result = new TreeSet<>(a);
    result.removeAll(b);
    return result;
}

String twoSum(int[] a, int wanted) {
    Map<Integer, Integer> seen = new HashMap<>();
    for (int i = 0; i < a.length; i++) {
        Integer j = seen.get(wanted - a[i]);
        if (j != null) return j + "+" + i;
        seen.put(a[i], i);
    }
    return "none";
}

int longestRun(int... numbers) {
    Set<Integer> all = new HashSet<>();
    for (int n : numbers) all.add(n);
    int best = 0;
    for (int n : all) {
        if (all.contains(n - 1)) continue;
        int length = 1;
        while (all.contains(n + length)) length++;
        best = Math.max(best, length);
    }
    return best;
}

int longestWithoutRepeat(String s) {
    Set<Character> window = new HashSet<>();
    int best = 0;
    int left = 0;
    for (int right = 0; right < s.length(); right++) {
        while (!window.add(s.charAt(right))) window.remove(s.charAt(left++));
        best = Math.max(best, right - left + 1);
    }
    return best;
}

void main() {
    Set<String> set = new HashSet<>();
    System.out.println(set.add("a") + " " + set.add("b") + " " + set.add("a") + " " + set.size() + " " + set.isEmpty());
    System.out.println(set.contains("a") + " " + set.contains("c") + " " + set.remove("a") + " " + set.remove("a") + " " + set);
    set.add(null);
    System.out.println(set.contains(null) + " " + set.size() + " " + set.remove(null) + " " + set);

    Set<Integer> a = new HashSet<>(List.of(1, 2, 3, 4, 5));
    Set<Integer> b = new HashSet<>(Arrays.asList(4, 5, 6, 4, 6));
    System.out.println(union(a, b) + " " + common(a, b) + " " + without(a, b) + " " + without(b, a) + " " + b.size());
    System.out.println(a.containsAll(List.of(1, 5)) + " " + a.containsAll(b) + " " + Collections.disjoint(a, Set.of(9)));
    System.out.println(a.equals(new TreeSet<>(List.of(5, 4, 3, 2, 1))) + " " + a.equals(b) + " " + a.hashCode());

    // This one keeps the order in which the elements came.
    Set<String> ordered = new LinkedHashSet<>();
    for (String s : "to be or not to be that is the question".split(" ")) ordered.add(s);
    System.out.println(ordered + " " + ordered.size());
    ordered.remove("or");
    ordered.add("be");
    ordered.add("or");
    ordered.removeIf(s -> s.length() == 3);
    System.out.println(ordered + " " + String.join("-", ordered));
    List<Integer> repeated = List.of(3, 1, 3, 2, 1);
    System.out.println(new ArrayList<>(new LinkedHashSet<>(repeated)) + " "
        + new LinkedHashSet<>(List.of(1, 2)).equals(Set.of(2, 1)));

    int sum = 0;
    Iterator<Integer> it = a.iterator();
    while (it.hasNext()) {
        int x = it.next();
        sum += x;
        if (x % 2 == 0) it.remove();
    }
    System.out.println(sum + " " + new TreeSet<>(a));

    Set<List<Integer>> sets = new HashSet<>();
    for (int i = 0; i < 20; i++) sets.add(List.of(i % 3, i % 2));
    Set<Set<Character>> letters = new HashSet<>();
    for (String w : "stop pots tops spot stops top".split(" ")) {
        Set<Character> chars = new HashSet<>();
        for (char c : w.toCharArray()) chars.add(c);
        letters.add(chars);
    }
    System.out.println(sets.size() + " " + letters.size() + " " + letters.contains(Set.of('p', 'o', 't')));

    System.out.println(twoSum(new int[] {2, 7, 11, 15}, 26) + " " + twoSum(new int[] {3, 3}, 6) + " "
        + twoSum(new int[] {1, 2}, 7));
    System.out.println(longestRun(100, 4, 200, 1, 3, 2, 2) + " " + longestRun() + " " + longestRun(-1, 0, 1));
    System.out.println(longestWithoutRepeat("abcabcbb") + " " + longestWithoutRepeat("bbbb") + " "
        + longestWithoutRepeat("pwwkew") + " " + longestWithoutRepeat(""));

    // A cycle in a sequence of numbers
    Set<Integer> seen = new HashSet<>();
    int n = 7;
    int steps = 0;
    while (seen.add(n)) {
        n = (n * n + 3) % 1009;
        steps++;
    }
    System.out.println("back at " + n + " after " + steps + ", " + seen.contains(n));
    Set<Long> many = new HashSet<>();
    for (long i = 0; i < 30000; i++) many.add(i * i % 9973);
    System.out.println(many.size());
}
