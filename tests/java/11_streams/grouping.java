// style: class
import java.util.*;
import java.util.function.*;
import java.util.stream.*;

// Collectors that make maps. All maps that are printed are sorted ones.
public class Grouping {
    enum Size { SMALL, LARGE }

    record Employee(String name, String team, int salary, int age) { }

    public static void main(String[] args) {
        List<Employee> staff = List.of(new Employee("Ann", "dev", 90, 31), new Employee("Bob", "ops", 60, 45),
            new Employee("Cid", "dev", 70, 28), new Employee("Dan", "hr", 50, 60), new Employee("Eve", "ops", 80, 33),
            new Employee("Fay", "dev", 85, 45));

        // The plain form gives a map in no certain order, so only look things up in it.
        Map<String, List<Employee>> plain = staff.stream().collect(Collectors.groupingBy(Employee::team));
        System.out.println(plain.size() + " " + plain.get("dev").size() + " " + plain.get("hr").get(0).name() + " "
            + plain.get("none"));

        TreeMap<String, List<String>> names = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.mapping(Employee::name, Collectors.toList())));
        System.out.println("names " + names);
        TreeMap<String, Long> counts = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.counting()));
        System.out.println("counts " + counts);
        TreeMap<String, Integer> sums = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.summingInt(Employee::salary)));
        System.out.println("sums " + sums);
        TreeMap<String, Double> averages = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.averagingInt(Employee::age)));
        System.out.println("averages " + averages);
        TreeMap<Integer, String> decades = staff.stream().collect(
            Collectors.groupingBy(e -> e.age() / 10 * 10, TreeMap::new,
                Collectors.mapping(Employee::name, Collectors.joining("+"))));
        System.out.println("decades " + decades);
        TreeMap<String, Integer> sizes = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.collectingAndThen(Collectors.toList(), List::size)));
        System.out.println("sizes " + sizes);

        TreeMap<String, Optional<Employee>> best = staff.stream().collect(
            Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.maxBy(Comparator.comparing(Employee::salary))));
        best.forEach((team, e) -> System.out.print(team + ":" + e.get().name() + " "));
        System.out.println();
        TreeMap<Size, TreeMap<String, Long>> twoLevels = staff.stream().collect(
            Collectors.groupingBy(e -> e.salary() > 75 ? Size.LARGE : Size.SMALL, TreeMap::new,
                Collectors.groupingBy(Employee::team, TreeMap::new, Collectors.counting())));
        System.out.println("two levels " + twoLevels);
        TreeMap<Character, List<String>> filtered = staff.stream().collect(
            Collectors.groupingBy(e -> e.name().charAt(1), TreeMap::new,
                Collectors.filtering(e -> e.age() < 40, Collectors.mapping(Employee::name, Collectors.toList()))));
        System.out.println("filtered " + filtered);

        // Two groups: always false and true
        Map<Boolean, List<Integer>> parts = Stream.of(1, 2, 3, 4, 5, 6).collect(Collectors.partitioningBy(n -> n % 3 == 0));
        System.out.println(parts + " " + parts.get(true));
        Map<Boolean, Long> old = staff.stream().collect(Collectors.partitioningBy(e -> e.age() > 100, Collectors.counting()));
        System.out.println(old);

        // toMap
        Map<String, Integer> salaries = staff.stream().collect(Collectors.toMap(Employee::name, Employee::salary));
        System.out.println(salaries.get("Eve") + " " + salaries.size() + " " + new TreeMap<>(salaries));
        TreeMap<Integer, String> joined = Stream.of("a", "bb", "cc", "d")
            .collect(Collectors.toMap(String::length, s -> s, (x, y) -> x + y, TreeMap::new));
        LinkedHashMap<String, Integer> inOrder = Stream.of("yy", "x", "zzz", "x")
            .collect(Collectors.toMap(Function.identity(), String::length, (x, y) -> x + y, LinkedHashMap::new));
        System.out.println(joined + " " + inOrder);
        try {
            Stream.of("a", "b", "a").collect(Collectors.toMap(s -> s, s -> 1));
        } catch (IllegalStateException e) {
            System.out.println("the same key twice");
        }

        // From one map to another
        Map<String, Integer> stock = new TreeMap<>(Map.of("nut", 5, "bolt", 0, "nail", 12));
        TreeMap<String, Integer> louder = stock.entrySet().stream().filter(e -> e.getValue() > 0)
            .collect(Collectors.toMap(e -> e.getKey().toUpperCase(), e -> e.getValue() * 2, (a, b) -> a, TreeMap::new));
        System.out.println(louder);
        System.out.println(stock.entrySet().stream().sorted(Map.Entry.comparingByValue()).map(Map.Entry::getKey).toList());
        System.out.println(stock.entrySet().stream().sorted(Map.Entry.<String, Integer>comparingByValue().reversed())
            .map(e -> e.getKey() + e.getValue()).toList());

        // Numbers about all
        IntSummaryStatistics ages = staff.stream().collect(Collectors.summarizingInt(Employee::age));
        System.out.println(ages.getMin() + " " + ages.getMax() + " " + ages.getSum() + " " + ages.getCount() + " "
            + ages.getAverage());
        long count = staff.stream().collect(Collectors.counting());
        double average = staff.stream().collect(Collectors.averagingDouble(Employee::salary));
        long total = staff.stream().collect(Collectors.summingLong(Employee::salary));
        int youngest = staff.stream().map(Employee::age).collect(Collectors.minBy(Comparator.naturalOrder())).get();
        System.out.println(count + " " + average + " " + total + " " + youngest);
        String both = staff.stream().collect(Collectors.teeing(
            Collectors.summingInt(Employee::salary), Collectors.counting(), (sum, n) -> sum + "/" + n));
        System.out.println(both);

        String text = "the quick brown fox jumps over the lazy dog and the cat and the end";
        TreeMap<String, Long> words = Arrays.stream(text.split(" "))
            .collect(Collectors.groupingBy(w -> w, TreeMap::new, Collectors.counting()));
        TreeMap<Long, TreeSet<String>> byCount = words.entrySet().stream().collect(
            Collectors.groupingBy(Map.Entry::getValue, TreeMap::new,
                Collectors.mapping(Map.Entry::getKey, Collectors.toCollection(TreeSet::new))));
        System.out.println(byCount);
    }
}
