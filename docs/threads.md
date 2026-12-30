# Threads in Eer

`multithread(...)` runs work on all processors. That is often all you need. Below it, there is everything that Java has, with the same classes: `Thread`, `synchronized`, `ExecutorService` and so on.

## multithread

```java
void main() {
    int[] squares = new int[1000];
    multithread(1000, i -> { squares[i] = i * i; });        // calls this with 0 to 999

    var names = List.of("ann", "bo", "cleo");
    multithread(names, name -> save(name));                 // with everything in a list

    List<int> sizes = multithread(names, name -> name.length());
    print(sizes);                                           // [3, 2, 4]

    multithread(() -> save("a"), () -> print("b"));         // different things at the same time
}

void save(String name) {}
```

- It returns when everything is done.
- If the lambda gives a value, all values come back as a list, in the usual order.
- Collections and arrays both work.
- The calls happen in any order, so they should not change the same variable. If they have to, see [locks](#threads-and-locks).
- If a call throws an exception, `multithread` throws it, too, and the work that has not begun yet is left out.
- One `multithread` inside another shares the same threads.

`sleep(500)` waits for 500 milliseconds.

`Parallel` has more for special cases:

```java
void main() {
    Parallel.threads = 2;                                   // at most two threads; 0 means all processors
    print(Parallel.sum(1000, i -> 1.0 / (i + 1)));          // the same for any number of threads
    double[] roots = new double[1_000_000];
    Parallel.run(roots.length, 10_000, (from, to) -> {      // pieces of 10,000 numbers
        for (int i = from; i < to; i++) roots[i] = Math.sqrt(i);
    });
}
```

The machine learning classes use all processors by themselves; see [there](machine-learning.md#use-all-processors).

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
    multithread(1000, i -> {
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
    multithread(words, w -> counts.merge(w, 1, (a, b) -> a + b));
    print(counts["to"], counts["not"]);
}
```

Reading a `ConcurrentHashMap` never waits. There are also `ConcurrentLinkedQueue`, `ArrayBlockingQueue`, `LinkedBlockingQueue`, `CopyOnWriteArrayList`, `ConcurrentSkipListMap` and more.

## What to know

- An `ArrayList` or `HashMap` that several threads change needs a lock. Without one, as in Java, the results can be wrong, an exception can appear, or a loop may never end. Memory stays intact.
- A program ends when all threads have ended, except for those with `setDaemon(true)`.
- A thread has room for calls of 16 MB. `new Thread(null, job, "name", bytes)` sets another size.
- There are no virtual threads yet.
- `parallelSort(array)` and Java's `parallelStream()` and `stream.parallel()` use all processors, too: `map`, `filter`, `forEach`, `reduce`, `sum` and the like run at the same time, and the results keep their order. What a collector such as `groupingBy` calls itself runs on one thread, so do the hard work in a `map` before it. For most things, `multithread(list, x -> ...)` is shorter.

## Later, or again and again

```java
void main() {
    after(50, () -> print("once, 50 milliseconds later"));

    int left = 3;
    Timer clock = null;
    clock = every(20, () -> {
        print("tick", left);
        if (--left == 0) clock.cancel();
    });
    print("the program goes on meanwhile");
}
```

The program ends when no timer is waiting any more, so an `every` that nobody cancels keeps it alive. Java's `Timer`, `TimerTask` and `ScheduledExecutorService` are there as well.
