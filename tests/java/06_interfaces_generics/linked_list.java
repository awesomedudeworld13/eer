// style: class
import java.util.Iterator;
import java.util.NoSuchElementException;
import java.util.function.Predicate;

// A doubly linked list written from scratch.
public class LinkedListTest {
    static class MyList<T> implements Iterable<T> {
        private static class Node<T> {
            T value;
            Node<T> previous;
            Node<T> next;

            Node(T value) { this.value = value; }
        }

        private Node<T> first;
        private Node<T> last;
        private int size;

        int size() { return size; }

        boolean isEmpty() { return first == null; }

        MyList<T> add(T value) {
            Node<T> node = new Node<>(value);
            if (last == null) {
                first = node;
            } else {
                last.next = node;
                node.previous = last;
            }
            last = node;
            size++;
            return this;
        }

        void addFirst(T value) {
            Node<T> node = new Node<>(value);
            node.next = first;
            if (first != null) first.previous = node;
            else last = node;
            first = node;
            size++;
        }

        private Node<T> node(int index) {
            if (index < 0 || index >= size) throw new IndexOutOfBoundsException("index " + index + ", size " + size);
            Node<T> n;
            if (index < size / 2) {
                n = first;
                for (int i = 0; i < index; i++) n = n.next;
            } else {
                n = last;
                for (int i = size - 1; i > index; i--) n = n.previous;
            }
            return n;
        }

        T get(int index) { return node(index).value; }

        T set(int index, T value) {
            Node<T> n = node(index);
            T old = n.value;
            n.value = value;
            return old;
        }

        private void unlink(Node<T> n) {
            if (n.previous == null) first = n.next;
            else n.previous.next = n.next;
            if (n.next == null) last = n.previous;
            else n.next.previous = n.previous;
            size--;
        }

        T removeAt(int index) {
            Node<T> n = node(index);
            unlink(n);
            return n.value;
        }

        int removeIf(Predicate<T> test) {
            int removed = 0;
            for (Node<T> n = first; n != null; n = n.next) {
                if (test.test(n.value)) {
                    unlink(n);
                    removed++;
                }
            }
            return removed;
        }

        int indexOf(T value) {
            int i = 0;
            for (T t : this) {
                if (value == null ? t == null : value.equals(t)) return i;
                i++;
            }
            return -1;
        }

        void reverse() {
            Node<T> n = first;
            while (n != null) {
                Node<T> next = n.next;
                n.next = n.previous;
                n.previous = next;
                n = next;
            }
            Node<T> t = first;
            first = last;
            last = t;
        }

        @Override
        public Iterator<T> iterator() {
            return new ListIterator<>(this);
        }

        private static class ListIterator<E> implements Iterator<E> {
            private Node<E> at;

            ListIterator(MyList<E> list) { at = list.first; }

            public boolean hasNext() { return at != null; }

            public E next() {
                if (at == null) throw new NoSuchElementException("end of list");
                E value = at.value;
                at = at.next;
                return value;
            }
        }

        String backwards() {
            StringBuilder sb = new StringBuilder("]");
            for (Node<T> n = last; n != null; n = n.previous) sb.append(n.value).append(n.previous != null ? " " : "");
            return sb.append('[').toString();
        }

        @Override
        public String toString() {
            StringBuilder sb = new StringBuilder("[");
            boolean comma = false;
            for (T t : this) {
                if (comma) sb.append(' ');
                sb.append(t);
                comma = true;
            }
            return sb.append(']').toString();
        }
    }

    public static void main(String[] args) {
        MyList<Integer> list = new MyList<>();
        System.out.println(list + " " + list.size() + " " + list.isEmpty());
        for (int i = 1; i <= 6; i++) list.add(i * 10);
        list.addFirst(5);
        System.out.println(list + " " + list.backwards() + " " + list.size());
        System.out.println(list.get(0) + " " + list.get(3) + " " + list.get(6));
        System.out.println(list.set(1, 11) + " " + list.removeAt(0) + " " + list.removeAt(5) + " " + list.removeAt(2));
        System.out.println(list);
        System.out.println(list.indexOf(50) + " " + list.indexOf(60) + " " + list.backwards());
        list.reverse();
        System.out.println(list + " " + list.backwards());
        int sum = 0;
        for (int x : list) sum += x;
        System.out.println("sum " + sum);
        System.out.println("removed " + list.removeIf(x -> x % 20 == 0) + " " + list + " " + list.backwards());
        System.out.println("removed " + list.removeIf(x -> true) + " " + list + " " + list.backwards() + " " + list.size());

        MyList<String> words = new MyList<String>().add("one").add(null).add("three");
        System.out.println(words + " " + words.indexOf(null) + " " + words.indexOf("three") + " " + words.get(2).length());
        try {
            words.get(3);
        } catch (IndexOutOfBoundsException e) {
            System.out.println(e.getMessage());
        }
        Iterator<String> it = words.iterator();
        while (it.hasNext()) it.next();
        try {
            it.next();
        } catch (NoSuchElementException e) {
            System.out.println(e.getMessage());
        }

        MyList<MyList<Integer>> nested = new MyList<>();
        for (int i = 0; i < 3; i++) {
            nested.add(new MyList<>());
            for (int j = 0; j <= i; j++) nested.get(i).add(i * j);
        }
        System.out.println(nested);
        for (MyList<Integer> inner : nested) for (int x : inner) System.out.print(x + ";");
        System.out.println();
    }
}
