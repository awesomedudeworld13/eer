// style: top-level
import java.util.*;

void main() {
    LinkedList<String> list = new LinkedList<>();
    list.add("b");
    list.addFirst("a");
    list.addLast("d");
    list.add(2, "c");
    System.out.println(list + " " + list.size() + " " + list.getFirst() + list.getLast() + list.get(1));
    System.out.println(list.removeFirst() + " " + list.removeLast() + " " + list + " " + list.indexOf("c") + " "
        + list.contains("a"));
    list.set(0, "x");
    list.addAll(List.of("y", "z", "x"));
    System.out.println(list + " " + list.remove(1) + " " + list.remove("x") + " " + list + " " + list.lastIndexOf("x"));

    // As a queue
    Queue<Integer> queue = new LinkedList<>();
    System.out.println(queue.poll() + " " + queue.peek() + " " + queue.isEmpty());
    for (int i = 1; i <= 4; i++) queue.offer(i * i);
    System.out.println(queue + " " + queue.peek() + " " + queue.poll() + " " + queue.remove() + " " + queue.element() + " "
        + queue);
    int round = 0;
    while (!queue.isEmpty()) {
        int x = queue.poll();
        if (x > 3 && round < 20) queue.add(x / 2);
        round++;
    }
    System.out.println("rounds " + round);

    // As a stack and as both at once
    LinkedList<Integer> deque = new LinkedList<>();
    deque.push(1);
    deque.push(2);
    deque.push(3);
    System.out.println(deque + " " + deque.pop() + " " + deque.peek() + " " + deque);
    deque.offerFirst(10);
    deque.offerLast(20);
    System.out.println(deque.peekFirst() + " " + deque.peekLast() + " " + deque.pollFirst() + " " + deque.pollLast() + " "
        + deque);

    // null is an element like any other here.
    LinkedList<String> withNull = new LinkedList<>();
    withNull.add(null);
    withNull.add("after");
    System.out.println(withNull + " " + withNull.indexOf(null) + " " + withNull.poll() + " " + withNull.size());

    ListIterator<String> it = list.listIterator();
    while (it.hasNext()) {
        int index = it.nextIndex();
        String s = it.next();
        if (index == 0) it.set(s + "!");
        else it.add("+" + index);
    }
    System.out.print(list + " backwards:");
    while (it.hasPrevious()) System.out.print(" " + it.previous());
    System.out.println();
    Iterator<String> down = list.descendingIterator();
    StringBuilder sb = new StringBuilder();
    while (down.hasNext()) sb.append(down.next());
    System.out.println(sb);

    // Who is left when every third is taken out of a circle
    LinkedList<Integer> circle = new LinkedList<>();
    for (int i = 1; i <= 41; i++) circle.add(i);
    StringBuilder last = new StringBuilder();
    while (circle.size() > 2) {
        circle.addLast(circle.removeFirst());
        circle.addLast(circle.removeFirst());
        int out = circle.removeFirst();
        if (circle.size() < 6) last.append(out).append(' ');
    }
    System.out.println(last + "left " + circle);

    LinkedList<Integer> numbers = new LinkedList<>(List.of(4, 8, 15, 16, 23, 42));
    numbers.removeIf(n -> n % 2 == 1);
    Collections.reverse(numbers);
    System.out.println(numbers + " " + numbers.equals(List.of(42, 16, 8, 4)) + " " + new ArrayList<>(numbers).equals(numbers));
    int sum = 0;
    for (int n : numbers) sum += n;
    System.out.println("sum " + sum);
    try {
        new LinkedList<Integer>().getFirst();
    } catch (NoSuchElementException e) {
        System.out.println("nothing first");
    }
}
