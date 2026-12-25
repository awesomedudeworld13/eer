// style: class
// uses: anonymous class
import java.util.*;
import java.util.function.*;

// Own classes in a for-each loop.
public class Iterators {
    static class Range implements Iterable<Integer> {
        private final int from;
        private final int to;
        private final int step;

        Range(int from, int to, int step) {
            this.from = from;
            this.to = to;
            this.step = step;
        }

        Range(int to) { this(0, to, 1); }

        public Iterator<Integer> iterator() {
            return new Iterator<Integer>() {
                private int next = from;

                public boolean hasNext() { return step > 0 ? next < to : next > to; }

                public Integer next() {
                    int result = next;
                    next += step;
                    return result;
                }
            };
        }
    }

    static class Fibonacci implements Iterator<Long> {
        private long a = 0;
        private long b = 1;
        private int left;

        Fibonacci(int count) { left = count; }

        public boolean hasNext() { return left > 0; }

        public Long next() {
            if (left-- <= 0) throw new NoSuchElementException();
            long result = a;
            a = b;
            b += result;
            return result;
        }
    }

    static class Noisy implements Iterable<String>, Iterator<String> {
        private final String[] items;
        private int at = 0;
        final StringBuilder log = new StringBuilder();

        Noisy(String... items) { this.items = items; }

        public Iterator<String> iterator() {
            log.append("iterator ");
            return this;
        }

        public boolean hasNext() {
            log.append("hasNext ");
            return at < items.length;
        }

        public String next() {
            log.append("next ");
            return items[at++];
        }
    }

    static <T> Iterable<T> filter(Iterable<T> source, Predicate<T> test) {
        return () -> new Iterator<T>() {
            private final Iterator<T> inner = source.iterator();
            private T ready;
            private boolean found = advance();

            private boolean advance() {
                while (inner.hasNext()) {
                    ready = inner.next();
                    if (test.test(ready)) return true;
                }
                return false;
            }

            public boolean hasNext() { return found; }

            public T next() {
                T result = ready;
                found = advance();
                return result;
            }
        };
    }

    static <A, B> Iterable<B> map(Iterable<A> source, Function<A, B> f) {
        return () -> {
            Iterator<A> inner = source.iterator();
            return new Iterator<B>() {
                public boolean hasNext() { return inner.hasNext(); }

                public B next() { return f.apply(inner.next()); }
            };
        };
    }

    static <T> List<T> collect(Iterable<T> source) {
        List<T> result = new ArrayList<>();
        for (T t : source) result.add(t);
        return result;
    }

    static class Words implements Iterable<String> {
        private final String text;

        Words(String text) { this.text = text; }

        @Override
        public Iterator<String> iterator() { return Arrays.asList(text.split(" ")).iterator(); }
    }

    public static void main(String[] args) {
        for (int i : new Range(5)) System.out.print(i + " ");
        for (int i : new Range(10, 0, -3)) System.out.print(i + " ");
        for (int i : new Range(3, 3, 1)) System.out.print("never " + i);
        System.out.println();
        Range twice = new Range(3);
        for (int a : twice) for (int b : twice) System.out.print(a * 3 + b + " ");
        System.out.println();

        Iterator<Long> fibonacci = new Fibonacci(12);
        long sum = 0;
        while (fibonacci.hasNext()) sum += fibonacci.next();
        System.out.println("sum " + sum);
        try {
            fibonacci.next();
        } catch (NoSuchElementException e) {
            System.out.println("no more");
        }

        Noisy noisy = new Noisy("a", "b");
        for (String s : noisy) noisy.log.append(s).append(' ');
        System.out.println(noisy.log.toString().trim());
        Noisy left = new Noisy("a", "b", "c");
        for (String s : left) if (s.equals("a")) break;
        System.out.println(left.log.toString().trim());

        System.out.println(collect(filter(new Range(20), x -> x % 7 == 3)));
        System.out.println(collect(map(filter(new Range(6), x -> x % 2 == 1), x -> "n" + x * x)));
        System.out.println(collect(filter(List.of(1, 2), x -> false)) + " " + collect(new Words("to be or")));

        new Range(4).forEach(x -> System.out.print(x * 2 + " "));
        new Words("last but not least").forEach(w -> System.out.print(w.charAt(0)));
        System.out.println();
        Iterator<Integer> rest = new Range(5).iterator();
        System.out.print(rest.next() + "" + rest.next() + ": ");
        rest.forEachRemaining(x -> System.out.print(x + " "));
        System.out.println(rest.hasNext());

        Iterator<Integer> numbers = List.of(1, 3, 5).iterator();
        Iterator<String> letters = List.of("a", "b", "c", "d").iterator();
        while (numbers.hasNext() && letters.hasNext()) System.out.print(numbers.next() + letters.next() + " ");
        System.out.println(letters.next());
        for (int x : new HashMap<Integer, Integer>().keySet()) System.out.println("never " + x);
        for (char c : "iterate".toCharArray()) System.out.print((char) (c - 32));
        System.out.println();
    }
}
