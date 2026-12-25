// style: class
// uses: (T[]) new Object[n], the usual way to make an array of a type parameter
import java.util.Arrays;

public class GenericArrayStack {
    static class ArrayStack<T> {
        private T[] items;
        private int size = 0;

        ArrayStack(int capacity) { items = (T[]) new Object[capacity]; }

        void push(T item) {
            if (size == items.length) items = Arrays.copyOf(items, size * 2);
            items[size++] = item;
        }

        T pop() {
            T item = items[--size];
            items[size] = null;
            return item;
        }

        T get(int i) { return items[i]; }

        int size() { return size; }

        int capacity() { return items.length; }
    }

    static class Ring<T> {
        private final T[] slots;
        private int start = 0;
        private int size = 0;

        Ring(int capacity) { slots = (T[]) new Object[capacity]; }

        boolean offer(T item) {
            if (size == slots.length) return false;
            slots[(start + size++) % slots.length] = item;
            return true;
        }

        T poll() {
            if (size == 0) return null;
            T item = slots[start];
            start = (start + 1) % slots.length;
            size--;
            return item;
        }
    }

    public static void main(String[] args) {
        ArrayStack<Integer> numbers = new ArrayStack<>(2);
        for (int i = 0; i < 9; i++) numbers.push(i * i);
        System.out.println(numbers.size() + " of " + numbers.capacity() + ", top " + numbers.get(numbers.size() - 1));
        int sum = 0;
        while (numbers.size() > 0) sum += numbers.pop();
        System.out.println("sum " + sum);

        ArrayStack<String> words = new ArrayStack<>(1);
        for (String w : "stack of words".split(" ")) words.push(w);
        System.out.println(words.pop() + " " + words.pop().length() + " " + words.pop().toUpperCase());

        Ring<Character> ring = new Ring<>(3);
        System.out.println(ring.offer('a') + " " + ring.offer('b') + " " + ring.offer('c') + " " + ring.offer('d'));
        System.out.println(ring.poll() + "" + ring.poll() + " " + ring.offer('e'));
        System.out.println(ring.poll() + "" + ring.poll() + ring.poll());
    }
}
