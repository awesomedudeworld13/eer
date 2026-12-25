// style: class
import java.util.*;

public class ArrayListBasics {
    public static void main(String[] args) {
        List<String> list = new ArrayList<>();
        System.out.println(list + " " + list.size() + " " + list.isEmpty());
        System.out.println(list.add("b") + " " + list.add("d") + " " + list);
        list.add(0, "a");
        list.add(2, "c");
        list.add(4, "e");
        System.out.println(list + " " + list.get(0) + list.get(4) + " " + list.size());
        System.out.println(list.set(1, "B") + " " + list + " " + list.remove(0) + " " + list + " " + list.remove("e") + " "
            + list.remove("zzz") + " " + list);

        list.add("d");
        list.add(null);
        System.out.println(list + " " + list.indexOf("d") + " " + list.lastIndexOf("d") + " " + list.indexOf("x") + " "
            + list.indexOf(null) + " " + list.contains("c") + " " + list.contains(null) + " " + list.contains("b"));
        list.clear();
        System.out.println(list + " " + list.isEmpty() + " " + list.contains(null));

        ArrayList<Integer> numbers = new ArrayList<>(100);
        for (int i = 0; i < 1000; i++) numbers.add(i * 7 % 101);
        long sum = 0;
        for (int n : numbers) sum += n;
        for (int i = 0; i < numbers.size(); i++) numbers.set(i, numbers.get(i) - 1);
        System.out.println(numbers.size() + " " + sum + " " + numbers.get(999) + " " + numbers.indexOf(50) + " "
            + numbers.lastIndexOf(50));
        while (numbers.size() > 5) numbers.remove(numbers.size() - 1);
        System.out.println(numbers);

        List<Integer> copy = new ArrayList<>(numbers);
        copy.add(77);
        System.out.println(numbers.size() + " " + copy.size() + " " + numbers.equals(copy) + " " + copy.containsAll(numbers));
        copy.addAll(numbers);
        copy.addAll(1, List.of(500, 600));
        System.out.println(copy + " " + copy.addAll(new ArrayList<>()));
        System.out.println(copy.removeAll(List.of(-1, 600)) + " " + copy + " " + copy.removeAll(List.of(12345)));
        System.out.println(copy.retainAll(Set.of(6, 13, 500)) + " " + copy);

        // A sub list is a window: changes go through to the list behind it.
        List<Integer> all = new ArrayList<>();
        for (int i = 0; i < 10; i++) all.add(i);
        List<Integer> middle = all.subList(3, 7);
        System.out.println(middle + " " + middle.size() + " " + middle.get(0) + " " + middle.indexOf(5));
        middle.set(0, 33);
        System.out.println(all);
        middle.clear();
        System.out.println(all + " " + middle);
        List<Integer> independent = new ArrayList<>(all.subList(0, 2));
        independent.set(0, 99);
        System.out.println(all.get(0) + " " + independent);
        Collections.reverse(all.subList(2, 5));
        System.out.println(all);

        String[] array = List.of("x", "y").toArray(new String[0]);
        Integer[] boxes = all.toArray(new Integer[all.size()]);
        Object[] objects = all.toArray();
        System.out.println(array.length + array[1] + " " + boxes[1] + " " + objects.length + " " + Arrays.toString(boxes));
        List<String> fixed = Arrays.asList("p", "q", "r");
        fixed.set(1, "Q");
        System.out.println(fixed + " " + String.join("+", fixed));

        List<Double> decimals = new ArrayList<>(List.of(2.5, -1.0, 1e10));
        decimals.add(1.0 / 3);
        List<Character> letters = new ArrayList<>();
        for (char c : "hello".toCharArray()) letters.add(c);
        List<Boolean> flags = List.of(true, false);
        System.out.println(decimals + " " + letters + " " + flags + " " + new ArrayList<>(List.of(1L << 40)));
        decimals.sort(null);
        letters.sort(Collections.reverseOrder());
        System.out.println(decimals + " " + letters);
        System.out.println(new ArrayList<>(List.of(1, 2)).equals(List.of(1, 2)) + " " + List.of(1, 2).equals(List.of(2, 1)) + " "
            + new ArrayList<String>().equals(new ArrayList<Integer>()));

        List<Integer> same = numbers;
        same.add(4242);
        System.out.println((same == numbers) + " " + numbers.get(numbers.size() - 1));
        for (int i = numbers.size() - 1; i >= 0; i--) if (numbers.get(i) % 2 == 0) numbers.remove(i);
        System.out.println(numbers);
        numbers.ensureCapacity(500);
        numbers.trimToSize();
        numbers.add(1);
        System.out.println(numbers + " " + numbers.size());
        int total = 0;
        for (var a : List.of(1, 2, 3)) for (var b : List.of(10, 20)) total += a * b;
        System.out.println("total " + total);
    }
}
