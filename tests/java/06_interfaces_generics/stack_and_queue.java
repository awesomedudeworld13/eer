// style: top-level
// uses: inner class
import java.util.*;

interface Container<T> {
    void put(T item);

    T take();

    int size();

    default boolean isEmpty() { return size() == 0; }

    default void putAll(List<T> items) { for (T item : items) put(item); }

    default String drain() {
        StringBuilder sb = new StringBuilder();
        while (!isEmpty()) sb.append(take()).append(' ');
        return sb.toString().trim();
    }
}

class ListStack<T> implements Container<T> {
    private final ArrayList<T> items = new ArrayList<>();

    public void put(T item) { items.add(item); }

    public T take() {
        if (items.isEmpty()) throw new IllegalStateException("empty stack");
        return items.remove(items.size() - 1);
    }

    public T peek() { return items.isEmpty() ? null : items.get(items.size() - 1); }

    public int size() { return items.size(); }
}

class LinkedQueue<T> implements Container<T> {
    class Node {
        final T item;
        Node next;

        Node(T item) { this.item = item; }
    }

    private Node head;
    private Node tail;
    private int size = 0;

    public void put(T item) {
        Node node = new Node(item);
        if (head == null) head = node;
        else tail.next = node;
        tail = node;
        size++;
    }

    public T take() {
        T item = head.item;
        head = head.next;
        if (head == null) tail = null;
        size--;
        return item;
    }

    public int size() { return size; }
}

class TwoStackQueue<T> implements Container<T> {
    private final ListStack<T> in = new ListStack<>();
    private final ListStack<T> out = new ListStack<>();
    int moves = 0;

    public void put(T item) { in.put(item); }

    public T take() {
        if (out.isEmpty()) {
            while (!in.isEmpty()) {
                out.put(in.take());
                moves++;
            }
        }
        return out.take();
    }

    public int size() { return in.size() + out.size(); }
}

class MinStack<T extends Comparable<T>> extends ListStack<T> {
    private final ListStack<T> minima = new ListStack<>();

    @Override
    public void put(T item) {
        super.put(item);
        if (minima.isEmpty() || item.compareTo(minima.peek()) <= 0) minima.put(item);
    }

    @Override
    public T take() {
        T item = super.take();
        if (item.compareTo(minima.peek()) == 0) minima.take();
        return item;
    }

    T min() { return minima.peek(); }
}

int evaluatePostfix(String text) {
    ListStack<Integer> stack = new ListStack<>();
    for (String token : text.split(" ")) {
        if (Character.isDigit(token.charAt(token.length() - 1))) {
            stack.put(Integer.parseInt(token));
            continue;
        }
        int b = stack.take();
        int a = stack.take();
        stack.put(token.equals("+") ? a + b : token.equals("-") ? a - b : token.equals("*") ? a * b : a / b);
    }
    return stack.take();
}

void main() {
    ListStack<String> stack = new ListStack<>();
    stack.put("a");
    stack.put("b");
    System.out.println(stack.peek() + " " + stack.take() + " " + stack.take() + " " + stack.peek() + " " + stack.isEmpty());
    try {
        stack.take();
    } catch (IllegalStateException e) {
        System.out.println(e.getMessage());
    }

    List<Integer> numbers = List.of(3, 1, 4, 1, 5, 9, 2, 6);
    List<Container<Integer>> containers = new ArrayList<>();
    containers.add(new ListStack<>());
    containers.add(new LinkedQueue<>());
    containers.add(new TwoStackQueue<>());
    containers.add(new MinStack<>());
    for (Container<Integer> c : containers) {
        c.putAll(numbers);
        int first = c.take();
        int second = c.take();
        c.put(first * second);
        System.out.println(c.size() + ": " + first + " " + second + " then " + c.drain());
    }

    TwoStackQueue<Character> queue = new TwoStackQueue<>();
    for (char c = 'a'; c < 'f'; c++) queue.put(c);
    System.out.print(queue.take() + "" + queue.take());
    queue.put('z');
    System.out.println(" " + queue.drain() + " moves " + queue.moves);

    MinStack<String> min = new MinStack<>();
    for (String w : "m f z b b q".split(" ")) {
        min.put(w);
        System.out.print(w + ">" + min.min() + " ");
    }
    System.out.println();
    while (min.size() > 1) {
        min.take();
        System.out.print(min.min() + " ");
    }
    System.out.println();

    System.out.println(evaluatePostfix("3 4 + 2 *") + " " + evaluatePostfix("100 7 - 3 / 2 -5 * +"));
    LinkedQueue<LinkedQueue<Integer>> lines = new LinkedQueue<>();
    for (int i = 0; i < 3; i++) {
        LinkedQueue<Integer> line = new LinkedQueue<>();
        for (int j = 0; j <= i; j++) line.put(i + j);
        lines.put(line);
    }
    while (!lines.isEmpty()) System.out.print("(" + lines.take().drain() + ") ");
    System.out.println();
}
