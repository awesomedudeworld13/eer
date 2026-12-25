// style: class
import java.util.*;

// Only the order in which elements come out is used, never the order inside.
public class PriorityQueues {
    record Task(String name, int priority, int number) implements Comparable<Task> {
        @Override
        public int compareTo(Task o) {
            return priority != o.priority ? Integer.compare(o.priority, priority) : Integer.compare(number, o.number);
        }
    }

    static <T> String drain(PriorityQueue<T> queue) {
        StringBuilder sb = new StringBuilder();
        while (!queue.isEmpty()) sb.append(queue.poll()).append(' ');
        return sb.toString().trim();
    }

    static List<Integer> largest(int[] a, int k) {
        PriorityQueue<Integer> best = new PriorityQueue<>();
        for (int x : a) {
            best.add(x);
            if (best.size() > k) best.poll();
        }
        List<Integer> result = new ArrayList<>();
        while (!best.isEmpty()) result.add(0, best.poll());
        return result;
    }

    static List<Integer> mergeSorted(List<List<Integer>> lists) {
        PriorityQueue<int[]> heads = new PriorityQueue<>((a, b) -> a[0] != b[0] ? a[0] - b[0] : a[1] - b[1]);
        for (int i = 0; i < lists.size(); i++) if (!lists.get(i).isEmpty()) heads.add(new int[] {lists.get(i).get(0), i, 0});
        List<Integer> result = new ArrayList<>();
        while (!heads.isEmpty()) {
            int[] h = heads.poll();
            result.add(h[0]);
            List<Integer> source = lists.get(h[1]);
            if (h[2] + 1 < source.size()) heads.add(new int[] {source.get(h[2] + 1), h[1], h[2] + 1});
        }
        return result;
    }

    // The middle value of everything seen so far, with two queues
    static class Median {
        private final PriorityQueue<Integer> low = new PriorityQueue<>(Collections.reverseOrder());
        private final PriorityQueue<Integer> high = new PriorityQueue<>();

        double add(int x) {
            if (low.isEmpty() || x <= low.peek()) low.add(x);
            else high.add(x);
            if (low.size() > high.size() + 1) high.add(low.poll());
            if (high.size() > low.size()) low.add(high.poll());
            return low.size() > high.size() ? low.peek() : (low.peek() + high.peek()) / 2.0;
        }
    }

    public static void main(String[] args) {
        PriorityQueue<Integer> queue = new PriorityQueue<>();
        System.out.println(queue.poll() + " " + queue.peek() + " " + queue.isEmpty());
        for (int x : new int[] {5, 3, 8, 1, 9, 2, 3}) queue.add(x);
        System.out.println(queue.size() + " " + queue.peek() + " " + queue.contains(8) + " " + queue.contains(7));
        System.out.println(queue.remove(8) + " " + queue.remove(100) + " " + queue.size() + " " + queue.poll() + " "
            + queue.remove());
        queue.offer(0);
        System.out.println(drain(queue));

        PriorityQueue<Integer> down = new PriorityQueue<>(Comparator.reverseOrder());
        down.addAll(List.of(4, 10, 7));
        Comparator<String> shortFirst = Comparator.comparing(String::length);
        PriorityQueue<String> words = new PriorityQueue<>(shortFirst.thenComparing(Comparator.naturalOrder()));
        words.addAll(List.of("pear", "fig", "apple", "kiwi", "date", "nut"));
        System.out.println(drain(down) + " | " + drain(words) + " | " + drain(new PriorityQueue<>(List.of("c", "a", "b"))));

        PriorityQueue<Task> tasks = new PriorityQueue<>();
        String[] names = {"write", "test", "sleep", "plan", "fix"};
        int[] priorities = {2, 5, 1, 5, 2};
        for (int i = 0; i < names.length; i++) tasks.add(new Task(names[i], priorities[i], i));
        while (tasks.size() > 1) {
            Task t = tasks.poll();
            System.out.print(t.name() + t.priority() + " ");
            if (t.priority() > 4) tasks.add(new Task(t.name() + "+", t.priority() - 4, t.number()));
        }
        System.out.println(tasks.peek());

        System.out.println(largest(new int[] {4, 9, 1, 7, 3, 9, 8, 2}, 3) + " " + largest(new int[] {1}, 3));
        System.out.println(mergeSorted(List.of(List.of(1, 4, 7), List.of(), List.of(2, 4, 6, 8), List.of(0))));
        Median median = new Median();
        for (int x : new int[] {5, 15, 1, 3, 8, 8, -20}) System.out.print(median.add(x) + " ");
        System.out.println();

        // Many elements
        PriorityQueue<Long> many = new PriorityQueue<>();
        long x = 1;
        for (int i = 0; i < 5000; i++) {
            x = (x * 1103515245 + 12345) % (1L << 31);
            many.add(x % 1000);
        }
        long previous = -1;
        boolean ordered = true;
        long sum = 0;
        int position = 0;
        while (!many.isEmpty()) {
            long next = many.poll();
            ordered &= next >= previous;
            previous = next;
            sum += next * position++;
        }
        System.out.println(ordered + " " + sum + " " + previous);

        // Joining ropes: always the two shortest
        PriorityQueue<Integer> ropes = new PriorityQueue<>(List.of(8, 4, 6, 12));
        int cost = 0;
        while (ropes.size() > 1) {
            int joined = ropes.poll() + ropes.poll();
            cost += joined;
            ropes.add(joined);
        }
        System.out.println("cost " + cost + " length " + ropes.peek());
        ropes.clear();
        try {
            ropes.add(null);
        } catch (NullPointerException e) {
            System.out.println("no null, size " + ropes.size());
        }
    }
}
