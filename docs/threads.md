# Threads in Eer

Threads work as in Java, with the same classes. If you know `Thread`, `synchronized` and `ExecutorService`, there is nothing new to learn. On top of that, `Parallel` makes the most common case short.

## Split work among all processors

```java
void main() {
    double[] roots = new double[1_000_000];
    Parallel.run(roots.length, 10_000, (from, to) -> {      // pieces of 10,000 numbers
        for (int i = from; i < to; i++) roots[i] = Math.sqrt(i);
    });
    print(roots[144]);

    print(Parallel.map(5, i -> "part " + i));               // the results in order
    print(Parallel.sum(1000, i -> 1.0 / (i + 1)));          // the same for any number of threads
    Parallel.forEach(List.of("a", "b"), name -> save(name));
}

void save(String name) {}
```

`run` returns when everything is done. If a part throws an exception, `run` throws it, too. Loops within loops share the same threads. `Parallel.threads = 2` limits how many there are.

The machine learning classes use this as well; see [there](machine-learning.md#use-all-processors).

## Threads and locks

```java
class Account {
    private long balance;

    synchronized void add(long amount) { balance += amount; }
    synchronized long balance() { return balance; }
}

void main() {
    var account = new Account();
    var threads = new ArrayList<Thread>();
    for (int i = 0; i < 4; i++) {
        var t = new Thread(() -> { for (int k = 0; k < 10_000; k++) account.add(1); });
        threads.add(t);
        t.start();
    }
    for (var t : threads) t.join();
    print(account.balance());
}
```

`synchronized (x) { ... }`, `wait`, `notify`, `volatile`, `ReentrantLock`, `Condition`, `Semaphore`, `CountDownLatch`, `CyclicBarrier` and the `Atomic` classes work, too.

Lambdas can change captured variables. That also holds for lambdas on several threads, and then such a variable needs a lock, like any other data that threads share:

```java
void main() {
    int count = 0;
    var lock = new Object();
    Parallel.run(1000, i -> {
        if (i % 7 == 0) synchronized (lock) { count++; }
    });
    print(count);
}
```

## Pools and futures

```java
void main() {
    try (var pool = Executors.newFixedThreadPool(4)) {
        Future<int> answer = pool.submit(() -> 6 * 7);
        print(answer.get());
    }

    var price = CompletableFuture.supplyAsync(() -> 20.0);
    var rate = CompletableFuture.supplyAsync(() -> 1.1);
    print(price.thenCombine(rate, (p, r) -> p * r).join());
}
```

`ScheduledExecutorService` and `ForkJoinPool` with `RecursiveTask` are there as well.

## Collections for several threads

```java
void main() {
    var words = List.of("to", "be", "or", "not", "to", "be");
    var counts = new ConcurrentHashMap<String, int>();
    Parallel.forEach(words, w -> counts.merge(w, 1, (a, b) -> a + b));
    print(counts["to"], counts["not"]);
}
```

Reading a `ConcurrentHashMap` never waits. There are also `ConcurrentLinkedQueue`, `ArrayBlockingQueue`, `LinkedBlockingQueue`, `CopyOnWriteArrayList`, `ConcurrentSkipListMap` and more.

## What to know

- An `ArrayList` or `HashMap` that several threads change needs a lock. Without one, as in Java, the results can be wrong, an exception can appear, or a loop may never end. Memory stays intact.
- A program ends when all threads have ended, except for those with `setDaemon(true)`.
- A thread has room for calls of 16 MB. `new Thread(null, job, "name", bytes)` sets another size.
- There are no virtual threads yet, and `parallelStream()` works, but on a single thread. Use `Parallel` instead.
