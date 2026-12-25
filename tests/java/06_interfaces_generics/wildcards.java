// style: class
// uses: wildcard
import java.util.*;
import java.util.function.*;

// `? extends T` to read from a collection, `? super T` to write to it.
public class Wildcards {
    static class Animal {
        final int weight;

        Animal(int weight) { this.weight = weight; }

        String kind() { return "animal"; }
    }

    static class Cat extends Animal {
        Cat(int weight) { super(weight); }

        @Override
        String kind() { return "cat"; }
    }

    static int totalWeight(List<? extends Animal> animals) {
        int total = 0;
        for (Animal a : animals) total += a.weight;
        return total;
    }

    static void addCats(List<? super Cat> list, int n) {
        for (int i = 1; i <= n; i++) list.add(new Cat(i));
    }

    static double sum(Collection<? extends Number> numbers) {
        double sum = 0;
        for (Number n : numbers) sum += n.doubleValue();
        return sum;
    }

    static int size(Collection<?> any) { return any.size(); }

    static <T> void copy(List<? extends T> from, List<? super T> to) { for (T t : from) to.add(t); }

    static <T> T best(List<? extends T> list, Comparator<? super T> order) {
        T best = null;
        for (T t : list) if (best == null || order.compare(t, best) > 0) best = t;
        return best;
    }

    static <T extends Comparable<? super T>> T smallest(Collection<? extends T> items) {
        Iterator<? extends T> it = items.iterator();
        T best = it.next();
        while (it.hasNext()) {
            T t = it.next();
            if (t.compareTo(best) < 0) best = t;
        }
        return best;
    }

    static <A, B> List<B> map(List<A> list, Function<? super A, ? extends B> f) {
        List<B> result = new ArrayList<>();
        for (A a : list) result.add(f.apply(a));
        return result;
    }

    public static void main(String[] args) {
        List<Cat> cats = new ArrayList<>();
        addCats(cats, 3);
        List<Animal> animals = new ArrayList<>();
        animals.add(new Animal(100));
        addCats(animals, 2);
        System.out.println(totalWeight(cats) + " " + totalWeight(animals));
        for (Animal a : animals) System.out.print(a.kind() + " ");
        System.out.println();

        System.out.println(sum(List.of(1, 2)) + " " + sum(Set.of(0.5)) + " " + sum(new ArrayDeque<Long>(List.of(1L, 2L))));
        System.out.println(size(cats) + " " + size(List.of("a")) + " " + size(new HashSet<Integer>()));
        List<Object> objects = new ArrayList<>();
        copy(List.of("x", "y"), objects);
        copy(List.of(1), objects);
        System.out.println(objects);

        Comparator<Animal> byWeight = (a, b) -> a.weight - b.weight;
        System.out.println(best(cats, byWeight).weight + " " + best(animals, byWeight).kind());
        System.out.println(smallest(List.of(3, 1, 2)) + " " + smallest(new TreeSet<>(List.of("b", "a"))));
        Function<Animal, String> describe = a -> a.kind() + a.weight;
        List<Object> described = map(cats, describe);
        System.out.println(described);
    }
}
