// style: top-level
import java.util.*;

boolean balanced(String s) {
    Deque<Character> open = new ArrayDeque<>();
    for (char c : s.toCharArray()) {
        switch (c) {
            case '(', '[', '{' -> open.push(c);
            case ')' -> { if (open.isEmpty() || open.pop() != '(') return false; }
            case ']' -> { if (open.isEmpty() || open.pop() != '[') return false; }
            case '}' -> { if (open.isEmpty() || open.pop() != '{') return false; }
            default -> { }
        }
    }
    return open.isEmpty();
}

// The largest number in every window of the given width
List<Integer> windowMaxima(int[] a, int width) {
    List<Integer> result = new ArrayList<>();
    Deque<Integer> best = new ArrayDeque<>();
    for (int i = 0; i < a.length; i++) {
        while (!best.isEmpty() && a[best.peekLast()] <= a[i]) best.pollLast();
        best.offerLast(i);
        if (best.peekFirst() <= i - width) best.pollFirst();
        if (i >= width - 1) result.add(a[best.peekFirst()]);
    }
    return result;
}

void main() {
    ArrayDeque<Integer> stack = new ArrayDeque<>();
    for (int i = 1; i <= 4; i++) stack.push(i);
    System.out.println(stack + " " + stack.peek() + " " + stack.pop() + " " + stack.pop() + " " + stack);

    ArrayDeque<String> queue = new ArrayDeque<>();
    queue.offer("a");
    queue.add("b");
    queue.addLast("c");
    System.out.println(queue + " " + queue.peek() + " " + queue.poll() + " " + queue.remove() + " " + queue + " " + queue.size());

    Deque<Integer> both = new ArrayDeque<>();
    for (int i = 0; i < 5; i++) {
        both.addFirst(-i);
        both.offerLast(i * 10);
    }
    System.out.println(both);
    System.out.println(both.getFirst() + " " + both.getLast() + " " + both.removeFirst() + " " + both.pollLast() + " "
        + both.peekFirst() + " " + both.peekLast());
    System.out.println(both.contains(20) + " " + both.contains(21) + " " + both.remove(20) + " " + both);
    both.addLast(0);
    System.out.println(both.removeFirstOccurrence(0) + " " + both + " " + both.removeLastOccurrence(0) + " " + both);

    ArrayDeque<Integer> empty = new ArrayDeque<>();
    System.out.println(empty.poll() + " " + empty.peek() + " " + empty.pollLast() + " " + empty.isEmpty() + " " + empty);
    try {
        empty.pop();
    } catch (NoSuchElementException e) {
        System.out.println("pop on empty");
    }

    // The contents wrap around and grow inside.
    ArrayDeque<Integer> ring = new ArrayDeque<>(4);
    long check = 0;
    for (int i = 0; i < 3000; i++) {
        ring.addLast(i);
        if (i % 3 == 0) ring.addFirst(-i);
        if (i % 2 == 0) check = check * 31 + ring.pollFirst();
        if (i % 5 == 0) check = check * 17 + ring.pollLast();
    }
    System.out.println(ring.size() + " " + ring.peekFirst() + " " + ring.peekLast() + " " + check);
    int index = 0;
    long weighted = 0;
    for (int x : ring) weighted += (long) x * index++;
    System.out.println(weighted);

    for (String s : new String[] {"(a[b]{c})", "(]", "((", "))", "", "{[()()]}[]"}) System.out.print(balanced(s) + " ");
    System.out.println();
    System.out.println(windowMaxima(new int[] {1, 3, -1, -3, 5, 3, 6, 7}, 3) + " " + windowMaxima(new int[] {9, 8, 7}, 2));

    Iterator<Integer> down = both.descendingIterator();
    while (down.hasNext()) System.out.print(down.next() + " ");
    System.out.println();
    ArrayDeque<Integer> copy = new ArrayDeque<>(List.of(1, 2, 3, 4, 5));
    copy.removeIf(x -> x % 2 == 0);
    System.out.println(copy + " " + new ArrayList<>(copy).get(1));
    copy.clear();
    copy.push(7);
    System.out.println(copy + " " + copy.size());
    ArrayDeque<int[]> pairs = new ArrayDeque<>();
    pairs.add(new int[] {1, 2});
    pairs.add(new int[] {3, 4});
    System.out.println(pairs.poll()[1] + pairs.poll()[0]);
}
