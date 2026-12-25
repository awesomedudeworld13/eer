// style: class
import java.util.*;

// The static methods of java.util.Collections
public class CollectionsClass {
    public static void main(String[] args) {
        List<Integer> list = new ArrayList<>(List.of(5, 3, 9, 1, 7, 3));
        Collections.sort(list);
        System.out.println("sort " + list);
        System.out.println("search " + Collections.binarySearch(list, 7) + " " + Collections.binarySearch(list, 4) + " "
            + Collections.binarySearch(list, 0) + " " + Collections.binarySearch(list, 100));
        Collections.sort(list, Collections.reverseOrder());
        System.out.println("down " + list + " " + Collections.binarySearch(list, 5, Collections.reverseOrder()));
        Collections.reverse(list);
        Collections.swap(list, 0, 5);
        System.out.println("swap " + list);
        System.out.println("max " + Collections.max(list) + ", min " + Collections.min(list) + ", by "
            + Collections.max(list, (a, b) -> b - a) + " "
            + Collections.min(List.of("bb", "a", "ccc"), Comparator.comparing(s -> -s.length())));
        System.out.println("frequency " + Collections.frequency(list, 3) + " " + Collections.frequency(list, 4) + " "
            + Collections.frequency(Arrays.asList("a", null, "b", null), null));

        Collections.rotate(list, 2);
        System.out.print("rotate " + list + " ");
        Collections.rotate(list, -3);
        System.out.println(list);
        Collections.replaceAll(list, 3, 33);
        System.out.println("replaceAll " + list);
        Collections.addAll(list, 100, 200);
        System.out.println("addAll " + list);
        Collections.fill(list, 0);
        System.out.println("fill " + list);

        List<String> copies = Collections.nCopies(4, "ab");
        System.out.println("nCopies " + copies + " " + String.join("", copies) + " "
            + new ArrayList<>(Collections.nCopies(3, 0)));
        System.out.println("disjoint " + Collections.disjoint(List.of(1, 2), List.of(3)) + " "
            + Collections.disjoint(List.of(1, 2), Set.of(2)));
        List<Integer> long1 = List.of(1, 2, 3, 1, 2, 3, 4);
        System.out.println("sub list " + Collections.indexOfSubList(long1, List.of(1, 2)) + " "
            + Collections.lastIndexOfSubList(long1, List.of(1, 2)) + " " + Collections.indexOfSubList(long1, List.of(4, 4)));
        List<Integer> target = new ArrayList<>(List.of(0, 0, 0, 0));
        Collections.copy(target, List.of(8, 9));
        System.out.println("copy " + target);

        List<Integer> empty = Collections.emptyList();
        Map<String, Integer> noMap = Collections.emptyMap();
        System.out.println("empty " + empty + " " + noMap + " " + empty.size() + " " + Collections.singletonList(5) + " "
            + Collections.singleton("x") + " " + Collections.singletonMap("k", 1));

        // Read-only views still follow the list behind them.
        List<Integer> source = new ArrayList<>(List.of(1, 2));
        List<Integer> view = Collections.unmodifiableList(source);
        source.add(3);
        System.out.println("view " + view + " " + view.get(2) + " " + view.equals(source));
        Map<String, Integer> map = new TreeMap<>(Map.of("a", 1));
        Map<String, Integer> mapView = Collections.unmodifiableMap(map);
        map.put("b", 2);
        System.out.println("map view " + mapView + " " + mapView.getOrDefault("c", 0));
        int refused = 0;
        try {
            view.add(4);
        } catch (UnsupportedOperationException e) {
            refused++;
        }
        try {
            mapView.put("c", 3);
        } catch (UnsupportedOperationException e) {
            refused++;
        }
        try {
            Collections.nCopies(3, "x").set(0, "y");
        } catch (UnsupportedOperationException e) {
            refused++;
        }
        try {
            for (Iterator<Integer> it = view.iterator(); it.hasNext(); ) {
                it.next();
                it.remove();
            }
        } catch (UnsupportedOperationException e) {
            refused++;
        }
        System.out.println("refused " + refused);

        // Shuffling with a fixed seed always gives the same order.
        List<Integer> cards = new ArrayList<>();
        for (int i = 1; i <= 10; i++) cards.add(i);
        Collections.shuffle(cards, new Random(42));
        System.out.println("shuffle " + cards);
        Collections.shuffle(cards, new Random(7));
        System.out.println("again " + cards);

        List<String> words = new ArrayList<>(List.of("pear", "Fig", "apple"));
        Collections.sort(words);
        System.out.print(words + " ");
        Collections.sort(words, String.CASE_INSENSITIVE_ORDER);
        System.out.println(words);
    }
}
