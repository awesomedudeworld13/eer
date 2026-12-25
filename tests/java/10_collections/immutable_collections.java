// style: top-level
import java.util.*;

int refused = 0;

void refuse(Runnable change) {
    try {
        change.run();
        System.out.println("this should have failed");
    } catch (UnsupportedOperationException e) {
        refused++;
    }
}

List<Integer> steps() {
    return List.of(1, 5, 10);
}

void main() {
    List<Integer> list = List.of(3, 1, 2);
    System.out.println(list + " " + list.get(0) + " " + list.size() + " " + list.contains(2) + " " + list.indexOf(2) + " "
        + list.subList(1, 3) + " " + List.of() + " " + List.of("one"));
    refuse(() -> list.add(4));
    refuse(() -> list.remove(0));
    refuse(() -> list.set(0, 9));
    refuse(() -> list.sort(null));
    refuse(() -> list.clear());
    refuse(() -> List.of().add(null));
    System.out.println("refused " + refused + " " + list);
    List<Integer> open = new ArrayList<>(list);
    open.add(4);
    Collections.sort(open);
    System.out.println(open + " " + list);

    // A copy does not follow the original, but elements that can change are shared.
    List<Integer> copy = List.copyOf(open);
    open.add(5);
    System.out.println(copy + " " + open.size());
    List<StringBuilder> shared = List.of(new StringBuilder("a"), new StringBuilder("b"));
    shared.get(0).append("!");
    System.out.println(shared);
    refuse(() -> copy.add(1));

    Set<String> set = Set.of("x", "y", "z");
    System.out.println(set.size() + " " + set.contains("y") + " " + set.contains("a") + " " + new TreeSet<>(set));
    refuse(() -> set.add("w"));
    Map<String, Integer> map = Map.of("one", 1, "two", 2);
    System.out.println(map.size() + " " + map.get("two") + " " + map.get("three") + " " + map.getOrDefault("three", 3) + " "
        + map.containsValue(1) + " " + new TreeMap<>(map));
    refuse(() -> map.put("three", 3));
    refuse(() -> map.remove("one"));
    refuse(() -> map.merge("one", 1, Integer::sum));
    Map<String, List<Integer>> larger = Map.ofEntries(Map.entry("odd", List.of(1, 3)), Map.entry("even", List.of(2, 4)));
    System.out.println(larger.get("odd") + " " + larger.get("even").get(1) + " " + Map.of().isEmpty());
    Map.Entry<String, Integer> entry = Map.entry("key", 7);
    System.out.println(entry + " " + entry.getKey() + " " + entry.getValue() + " " + entry.equals(Map.entry("key", 7)));
    refuse(() -> entry.setValue(8));

    int wrong = 0;
    String nothing = null;
    try {
        List.of("a", nothing);
    } catch (NullPointerException e) {
        wrong++;
    }
    try {
        Set.of(1, 1);
    } catch (IllegalArgumentException e) {
        wrong += 10;
    }
    try {
        Map.of("k", 1, "k", 2);
    } catch (IllegalArgumentException e) {
        wrong += 100;
    }
    try {
        List.copyOf(Arrays.asList(1, null));
    } catch (NullPointerException e) {
        wrong += 1000;
    }
    System.out.println("wrong " + wrong + ", refused " + refused);

    // Between fixed and open: the elements can be set, the size stays.
    String[] array = {"p", "q"};
    List<String> window = Arrays.asList(array);
    window.set(0, "P");
    array[1] = "Q";
    System.out.println(window + " " + array[0] + " " + window.contains("Q"));
    refuse(() -> window.add("r"));
    refuse(() -> window.remove(0));
    window.sort(Comparator.reverseOrder());
    System.out.println(Arrays.toString(array) + " refused " + refused);

    int sum = 0;
    for (int s : steps()) for (int t : steps()) sum += s * t;
    System.out.println(sum + " " + steps().equals(List.of(1, 5, 10)) + " " + List.of(1, 2).equals(Arrays.asList(1, 2)) + " "
        + Set.of(1, 2).equals(new TreeSet<>(List.of(2, 1))) + " " + Map.of(1, 2).equals(new HashMap<>(Map.of(1, 2))));
}
