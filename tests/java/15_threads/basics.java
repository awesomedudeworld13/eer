// style: class
import java.util.*;
import java.util.concurrent.atomic.*;

public class Main {
    static int shared = 0;
    static final Object lock = new Object();
    static volatile boolean stop;
    static volatile double level = 0.5;

    static class Counter {
        private int count;
        private static int all;
        synchronized void add() { count++; }
        synchronized int get() { return count; }
        static synchronized void addAll(int n) { all += n; }
        static int total() { synchronized (Counter.class) { return all; } }
    }

    static class Worker extends Thread {
        final int from, to;
        long sum;
        Worker(int from, int to) { this.from = from; this.to = to; }
        @Override public void run() {
            for (int i = from; i < to; i++) sum += i;
        }
    }

    static class Lazy {
        static final int VALUE;
        static {
            System.out.println("setting up Lazy");
            VALUE = 42;
        }
    }

    static int locked(int n) {
        synchronized (lock) {
            if (n > 3) return n * 2;
            for (int i = 0; i < 10; i++) {
                if (i == n) break;
                if (i == 7) continue;
                shared++;
            }
        }
        return n;
    }

    public static void main(String[] args) throws Exception {
        // Counting together.
        Counter counter = new Counter();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 8; t++) {
            Thread thread = new Thread(() -> {
                for (int i = 0; i < 20000; i++) {
                    counter.add();
                    Counter.addAll(2);
                    synchronized (lock) { shared++; }
                }
            }, "worker " + t);
            threads.add(thread);
            thread.start();
        }
        for (Thread t : threads) t.join();
        System.out.println(counter.get() + " " + Counter.total() + " " + shared);

        // Classes that extend Thread.
        Worker[] workers = new Worker[4];
        for (int i = 0; i < 4; i++) {
            workers[i] = new Worker(i * 1000, (i + 1) * 1000);
            workers[i].start();
        }
        long sum = 0;
        for (Worker w : workers) {
            w.join();
            sum += w.sum;
        }
        System.out.println(sum);

        // Names and states.
        Thread main = Thread.currentThread();
        System.out.println(main.getName() + " " + main.isDaemon() + " " + main.isAlive());
        Thread named = new Thread(() -> System.out.println("in " + Thread.currentThread().getName()));
        named.setName("special");
        System.out.println(named.getState() + " " + named.isAlive());
        named.start();
        named.join();
        System.out.println(named.getState() + " " + named.isAlive());
        try {
            named.start();
        } catch (IllegalThreadStateException e) {
            System.out.println("cannot start twice");
        }

        // Wait and notify: ping pong.
        final int[] turn = {0};
        final StringBuilder log = new StringBuilder();
        Thread[] players = new Thread[2];
        for (int p = 0; p < 2; p++) {
            final int me = p;
            players[p] = new Thread(() -> {
                for (int i = 0; i < 5; i++) {
                    synchronized (turn) {
                        try {
                            while (turn[0] % 2 != me) turn.wait();
                        } catch (InterruptedException e) {
                            return;
                        }
                        log.append(me == 0 ? "ping " : "pong ");
                        turn[0]++;
                        turn.notifyAll();
                    }
                }
            });
            players[p].start();
        }
        for (Thread p : players) p.join();
        System.out.println(log.toString().trim());

        // Stopping through a volatile variable, and an interrupt.
        Thread spinner = new Thread(() -> {
            long rounds = 0;
            while (!stop) rounds++;
            level += rounds > 0 ? 1 : 2;
        });
        spinner.start();
        Thread.sleep(20);
        stop = true;
        spinner.join();
        System.out.println(level > 1);
        Thread sleeper = new Thread(() -> {
            try {
                Thread.sleep(100000);
                System.out.println("slept");
            } catch (InterruptedException e) {
                System.out.println("woken: " + e.getMessage() + " " + Thread.currentThread().isInterrupted());
            }
        });
        sleeper.start();
        sleeper.interrupt();
        sleeper.join();
        Thread.currentThread().interrupt();
        System.out.println(Thread.interrupted() + " " + Thread.interrupted());

        // Exceptions leave the lock behind.
        try {
            synchronized (lock) { throw new IllegalStateException("inside"); }
        } catch (IllegalStateException e) {
            System.out.println(e.getMessage() + " " + Thread.holdsLock(lock));
        }
        System.out.println(locked(9) + " " + locked(2) + " " + Thread.holdsLock(lock));
        Thread other = new Thread(() -> { synchronized (lock) { System.out.println("other has the lock"); } });
        other.start();
        other.join();
        synchronized (lock) { synchronized (lock) { System.out.println(Thread.holdsLock(lock)); } }
        try {
            lock.notify();
        } catch (IllegalMonitorStateException e) {
            System.out.println(e.getMessage());
        }
        synchronized (lock) { lock.wait(5); }

        // An exception ends only its own thread.
        Thread failing = new Thread(() -> { throw new RuntimeException("oops"); });
        failing.setUncaughtExceptionHandler((t, e) -> System.out.println("caught " + e));
        failing.start();
        failing.join();

        // Static fields are set once, whoever comes first.
        Thread[] users = new Thread[6];
        AtomicInteger seen = new AtomicInteger();
        for (int i = 0; i < users.length; i++) {
            users[i] = new Thread(() -> seen.addAndGet(Lazy.VALUE));
            users[i].start();
        }
        for (Thread u : users) u.join();
        System.out.println(seen);

        // Values of each thread.
        ThreadLocal<Integer> own = ThreadLocal.withInitial(() -> 7);
        own.set(8);
        Thread reader = new Thread(() -> System.out.println("own: " + own.get()));
        reader.start();
        reader.join();
        System.out.println("own: " + own.get());
        own.remove();
        System.out.println("own: " + own.get());

        // The program waits for this one.
        new Thread(() -> {
            try { Thread.sleep(30); } catch (InterruptedException e) {}
            System.out.println("last");
        }).start();
        System.out.println("end of main");
    }
}
