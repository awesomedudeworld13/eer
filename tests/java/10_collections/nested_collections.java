// style: class
import java.util.*;

public class NestedCollections {
    record Sale(String city, String item, int amount) { }

    static List<List<Integer>> pascal(int rows) {
        List<List<Integer>> triangle = new ArrayList<>();
        for (int r = 0; r < rows; r++) {
            List<Integer> row = new ArrayList<>();
            for (int c = 0; c <= r; c++) {
                row.add(c == 0 || c == r ? 1 : triangle.get(r - 1).get(c - 1) + triangle.get(r - 1).get(c));
            }
            triangle.add(row);
        }
        return triangle;
    }

    static List<List<Integer>> transpose(List<List<Integer>> m) {
        List<List<Integer>> result = new ArrayList<>();
        for (int c = 0; c < m.get(0).size(); c++) {
            List<Integer> column = new ArrayList<>();
            for (List<Integer> row : m) column.add(row.get(c));
            result.add(column);
        }
        return result;
    }

    public static void main(String[] args) {
        System.out.println(pascal(6));
        List<List<Integer>> matrix = List.of(List.of(1, 2, 3), List.of(4, 5, 6));
        System.out.println(transpose(matrix) + " " + transpose(transpose(matrix)).equals(matrix));

        List<Sale> sales = List.of(new Sale("Rome", "tea", 5), new Sale("Oslo", "ski", 7), new Sale("Rome", "ice", 9),
            new Sale("Rome", "tea", 1), new Sale("Oslo", "tea", 2));
        Map<String, Map<String, Integer>> totals = new TreeMap<>();
        for (Sale s : sales) totals.computeIfAbsent(s.city(), k -> new TreeMap<>()).merge(s.item(), s.amount(), Integer::sum);
        System.out.println(totals + " " + totals.get("Rome").get("tea"));
        for (Map.Entry<String, Map<String, Integer>> city : totals.entrySet()) {
            int sum = 0;
            for (int v : city.getValue().values()) sum += v;
            System.out.print(city.getKey() + " " + sum + " ");
        }
        System.out.println();
        Map<String, List<Sale>> byItem = new LinkedHashMap<>();
        for (Sale s : sales) {
            if (!byItem.containsKey(s.item())) byItem.put(s.item(), new ArrayList<>());
            byItem.get(s.item()).add(s);
        }
        for (String item : byItem.keySet()) System.out.print(item + ":" + byItem.get(item).size() + " ");
        System.out.println(byItem.get("ski"));

        // A graph
        Map<String, Set<String>> friends = new TreeMap<>();
        String[] pairs = {"ann-bob", "bob-cid", "cid-dan", "ann-eve", "fay-gus"};
        for (String p : pairs) {
            String[] two = p.split("-");
            friends.computeIfAbsent(two[0], k -> new TreeSet<>()).add(two[1]);
            friends.computeIfAbsent(two[1], k -> new TreeSet<>()).add(two[0]);
        }
        System.out.println(friends);
        List<Set<String>> groups = new ArrayList<>();
        Set<String> seen = new HashSet<>();
        for (String person : friends.keySet()) {
            if (seen.contains(person)) continue;
            Set<String> group = new TreeSet<>();
            Deque<String> todo = new ArrayDeque<>(List.of(person));
            while (!todo.isEmpty()) {
                String p = todo.poll();
                if (!seen.add(p)) continue;
                group.add(p);
                todo.addAll(friends.get(p));
            }
            groups.add(group);
        }
        System.out.println(groups);

        // A shallow copy shares the inner lists, a deep copy does not.
        List<List<String>> original = new ArrayList<>();
        original.add(new ArrayList<>(List.of("a")));
        original.add(new ArrayList<>(List.of("b")));
        List<List<String>> shallow = new ArrayList<>(original);
        List<List<String>> deep = new ArrayList<>();
        for (List<String> inner : original) deep.add(new ArrayList<>(inner));
        original.get(0).add("x");
        original.add(List.of("c"));
        System.out.println(original + " " + shallow + " " + deep);
        List<List<Integer>> same = new ArrayList<>(Collections.nCopies(3, new ArrayList<>()));
        same.get(0).add(1);
        System.out.println(same);

        // Arrays inside collections and the other way around
        List<int[]> ranges = new ArrayList<>(List.of(new int[] {8, 10}, new int[] {1, 3}, new int[] {2, 6}, new int[] {15, 18}));
        ranges.sort((a, b) -> a[0] - b[0]);
        List<int[]> merged = new ArrayList<>();
        for (int[] r : ranges) {
            if (!merged.isEmpty() && merged.get(merged.size() - 1)[1] >= r[0]) {
                int[] last = merged.get(merged.size() - 1);
                last[1] = Math.max(last[1], r[1]);
            } else {
                merged.add(r);
            }
        }
        for (int[] r : merged) System.out.print(Arrays.toString(r) + " ");
        System.out.println();
        Map<Character, int[]> positions = new TreeMap<>();
        String text = "banana";
        for (int i = 0; i < text.length(); i++) {
            int[] p = positions.computeIfAbsent(text.charAt(i), k -> new int[] {99, -1, 0});
            p[0] = Math.min(p[0], i);
            p[1] = i;
            p[2]++;
        }
        for (Map.Entry<Character, int[]> e : positions.entrySet()) {
            System.out.print(e.getKey() + Arrays.toString(e.getValue()) + " ");
        }
        System.out.println();

        Map<Integer, Map<Integer, List<String>>> deepMap = new TreeMap<>();
        for (String w : "a bb cc ddd e ff aaa".split(" ")) {
            deepMap.computeIfAbsent(w.length(), k -> new TreeMap<>())
                .computeIfAbsent(w.charAt(0) % 2, k -> new ArrayList<>()).add(w);
        }
        System.out.println(deepMap + " " + deepMap.get(2).get(0).get(1));
        Deque<List<Integer>> levels = new ArrayDeque<>();
        levels.push(List.of(1));
        levels.push(List.of(2, 3));
        System.out.println(levels + " " + levels.peek().get(1));
    }
}
