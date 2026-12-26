// style: class
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.concurrent.locks.*;

public class Main {
    interface Job { void run(int thread) throws Exception; }

    /** Runs a job on several threads and waits for them. */
    static void together(int count, Job job) throws Exception {
        Thread[] all = new Thread[count];
        for (int i = 0; i < count; i++) {
            final int n = i;
            all[i] = new Thread(() -> {
                try { job.run(n); } catch (Exception e) { System.out.println("failed: " + e); }
            });
            all[i].start();
        }
        for (Thread t : all) t.join();
    }

    static class Account {
        private final Lock lock = new ReentrantLock();
        private int money = 1000;
        static void move(Account a, Account b, int amount) {
            Account first = System.identityHashCode(a) < System.identityHashCode(b) ? a : b, second = first == a ? b : a;
            first.lock.lock();
            try {
                second.lock.lock();
                try { a.money -= amount; b.money += amount; } finally { second.lock.unlock(); }
            } finally { first.lock.unlock(); }
        }
    }

    static class Buffer<T> {
        private final Object[] items = new Object[4];
        private int count, in, out;
        private final ReentrantLock lock = new ReentrantLock();
        private final Condition notFull = lock.newCondition(), notEmpty = lock.newCondition();
        void put(T item) throws InterruptedException {
            lock.lock();
            try {
                while (count == items.length) notFull.await();
                items[in] = item;
                in = (in + 1) % items.length;
                count++;
                notEmpty.signal();
            } finally { lock.unlock(); }
        }
        @SuppressWarnings("unchecked") T take() throws InterruptedException {
            lock.lock();
            try {
                while (count == 0) notEmpty.await();
                T item = (T) items[out];
                out = (out + 1) % items.length;
                count--;
                notFull.signal();
                return item;
            } finally { lock.unlock(); }
        }
    }

    public static void main(String[] args) throws Exception {
        ConcurrentHashMap<String, Integer> words = new ConcurrentHashMap<>();
        String[] text = "the quick brown fox jumps over the lazy dog the end".split(" ");
        together(6, t -> { for (int i = 0; i < 500; i++) for (String w : text) words.merge(w, 1, Integer::sum); });
        System.out.println(new TreeMap<>(words) + " " + words.size());
        ConcurrentMap<Integer, List<Integer>> groups = new ConcurrentHashMap<>();
        together(4, t -> {
            for (int i = 0; i < 1000; i++) groups.computeIfAbsent(i % 10, k -> Collections.synchronizedList(new ArrayList<>())).add(i);
        });
        int items = 0;
        for (List<Integer> g : groups.values()) items += g.size();
        System.out.println(groups.size() + " " + items);
        for (Integer key : groups.keySet()) if (key % 2 == 0) groups.remove(key);
        System.out.println(new TreeSet<>(groups.keySet()));
        try { words.put(null, 1); } catch (NullPointerException e) { System.out.println("no null"); }

        AtomicLong sum = new AtomicLong();
        LongAdder adder = new LongAdder();
        AtomicIntegerArray slots = new AtomicIntegerArray(3);
        AtomicReference<String> longest = new AtomicReference<>("");
        together(5, t -> {
            for (int i = 0; i < 2000; i++) {
                sum.addAndGet(i);
                adder.increment();
                slots.incrementAndGet(i % 3);
                String mine = "x".repeat(i % 17);
                longest.updateAndGet(old -> mine.length() > old.length() ? mine : old);
            }
        });
        System.out.println(sum + " " + adder.sum() + " " + slots + " " + longest.get().length());
        AtomicInteger n = new AtomicInteger(5);
        System.out.println(n.getAndIncrement() + " " + n.compareAndSet(6, 10) + " " + n.compareAndSet(6, 11) + " " + n.accumulateAndGet(3, Math::max) + " " + n);

        Account a = new Account(), b = new Account();
        together(4, t -> { for (int i = 0; i < 2000; i++) { if (t % 2 == 0) Account.move(a, b, 1); else Account.move(b, a, 1); } });
        System.out.println(a.money + " " + b.money);

        Buffer<Integer> buffer = new Buffer<>();
        AtomicLong taken = new AtomicLong();
        together(6, t -> {
            for (int i = 1; i <= 1000; i++) { if (t < 3) buffer.put(i); else taken.addAndGet(buffer.take()); }
        });
        System.out.println(taken);

        BlockingQueue<Integer> queue = new ArrayBlockingQueue<>(3);
        AtomicLong received = new AtomicLong();
        together(4, t -> {
            if (t < 2) {
                for (int i = 0; i < 1000; i++) queue.put(i);
                queue.put(-1);
            } else {
                for (int x; (x = queue.take()) >= 0;) received.addAndGet(x);
            }
        });
        System.out.println(received + " " + queue.isEmpty() + " " + queue.poll(5, TimeUnit.MILLISECONDS) + " " + queue.remainingCapacity());

        ReadWriteLock rw = new ReentrantReadWriteLock();
        int[] pair = new int[2];
        AtomicInteger wrong = new AtomicInteger();
        together(6, t -> {
            for (int i = 0; i < 500; i++) {
                if (t < 2) {
                    rw.writeLock().lock();
                    try { pair[0]++; pair[1]++; } finally { rw.writeLock().unlock(); }
                } else {
                    rw.readLock().lock();
                    try { if (pair[0] != pair[1]) wrong.incrementAndGet(); } finally { rw.readLock().unlock(); }
                }
            }
        });
        System.out.println(pair[0] + " " + wrong);

        Semaphore permits = new Semaphore(2);
        AtomicInteger inside = new AtomicInteger(), most = new AtomicInteger();
        together(6, t -> {
            for (int i = 0; i < 100; i++) {
                permits.acquire();
                most.accumulateAndGet(inside.incrementAndGet(), Math::max);
                inside.decrementAndGet();
                permits.release();
            }
        });
        System.out.println((most.get() <= 2) + " " + permits.availablePermits() + " " + permits.tryAcquire(3));

        CyclicBarrier barrier = new CyclicBarrier(3, () -> System.out.print("round "));
        together(3, t -> { for (int i = 0; i < 4; i++) barrier.await(); });
        System.out.println();

        List<Integer> copy = new CopyOnWriteArrayList<>(List.of(1, 2, 3));
        for (int x : copy) copy.add(x * 10);
        System.out.println(copy);
        Queue<Integer> open = new ConcurrentLinkedQueue<>();
        together(3, t -> { for (int i = 0; i < 100; i++) open.add(i); });
        System.out.println(open.size());
        Map<String, Integer> sorted = new ConcurrentSkipListMap<>(Map.of("b", 2, "a", 1, "c", 3));
        for (String k : sorted.keySet()) sorted.remove("c");
        System.out.println(sorted);
        ReentrantLock lock = new ReentrantLock();
        lock.lock();
        together(1, t -> System.out.println(lock.tryLock() + " " + lock.tryLock(5, TimeUnit.MILLISECONDS) + " " + lock.isLocked()));
        lock.unlock();
        System.out.println(lock.isLocked() + " " + lock.isHeldByCurrentThread());
        try { lock.unlock(); } catch (IllegalMonitorStateException e) { System.out.println("not locked"); }
        Thread waiting = new Thread(() -> { LockSupport.park(); System.out.println("unparked"); });
        waiting.start();
        LockSupport.unpark(waiting);
        waiting.join();
    }
}
