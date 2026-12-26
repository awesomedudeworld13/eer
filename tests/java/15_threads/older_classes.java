// style: class
import java.util.*;

public class older_classes {
    static void on(int threads, Runnable job) throws InterruptedException {
        List<Thread> all = new ArrayList<>();
        for (int i = 0; i < threads; i++) {
            Thread t = new Thread(job);
            all.add(t);
            t.start();
        }
        for (Thread t : all) t.join();
    }

    public static void main(String[] args) throws InterruptedException {
        Stack<Integer> stack = new Stack<>();
        for (int i = 0; i < 100; i++) stack.push(i);
        int sum = 0;
        while (stack.size() > 50) sum += stack.pop();
        System.out.println(sum + " " + stack.peek() + " " + stack.search(3) + " " + stack.empty());

        Vector<Integer> vector = new Vector<>();
        Hashtable<Integer, Integer> table = new Hashtable<>();
        StringBuffer text = new StringBuffer();
        on(4, () -> {
            for (int i = 0; i < 20000; i++) {
                vector.add(i);
                table.merge(i % 100, 1, Integer::sum);
                text.append("ab");
                stack.push(i);
                stack.pop();
            }
        });
        System.out.println(vector.size() + " " + table.size() + " " + table.get(7) + " " + text.length());
        System.out.println(text.indexOf("bb") + " " + text.lastIndexOf("aa") + " " + stack.size());
        long total = 0;
        for (int v : vector) total += v;
        System.out.println(total + " " + vector.firstElement().equals(vector.elementAt(0)));
        try {
            table.put(1, null);
        } catch (NullPointerException e) {
            System.out.println("no null");
        }
    }
}
