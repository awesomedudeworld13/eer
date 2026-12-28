// style: class
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import java.util.stream.*;

public class Main {
    static class Sum extends RecursiveTask<Long> {
        final int[] a; final int from, to;
        Sum(int[] a, int from, int to) { this.a = a; this.from = from; this.to = to; }
        @Override protected Long compute() {
            if (to - from < 500) {
                long sum = 0;
                for (int i = from; i < to; i++) sum += a[i];
                return sum;
            }
            int mid = (from + to) >>> 1;
            Sum left = new Sum(a, from, mid), right = new Sum(a, mid, to);
            left.fork();
            return right.compute() + left.join();
        }
    }
    static class Sort extends RecursiveAction {
        final int[] a; final int from, to;
        Sort(int[] a, int from, int to) { this.a = a; this.from = from; this.to = to; }
        @Override protected void compute() {
            if (to - from < 100) { Arrays.sort(a, from, to); return; }
            int mid = (from + to) >>> 1;
            invokeAll(new Sort(a, from, mid), new Sort(a, mid, to));
            int[] merged = new int[to - from];
            int i = from, j = mid;
            for (int k = 0; k < merged.length; k++) merged[k] = j >= to || i < mid && a[i] <= a[j] ? a[i++] : a[j++];
            System.arraycopy(merged, 0, a, from, merged.length);
        }
    }

    public static void main(String[] args) throws Exception {
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<Integer>> futures = new ArrayList<>();
        for (int i = 0; i < 10; i++) {
            final int n = i;
            futures.add(pool.submit(() -> n * n));
        }
        int total = 0;
        for (Future<Integer> f : futures) total += f.get();
        System.out.println(total);

        AtomicInteger done = new AtomicInteger();
        for (int i = 0; i < 100; i++) pool.execute(done::incrementAndGet);
        List<Callable<String>> tasks = new ArrayList<>();
        for (String s : List.of("a", "b", "c")) tasks.add(() -> s + s);
        for (Future<String> f : pool.invokeAll(tasks)) System.out.print(f.get() + " ");
        System.out.println();
        String any = pool.invokeAny(List.of(() -> "same", () -> "same"));
        System.out.println(any);

        Future<Integer> failing = pool.submit(() -> { if (done.get() >= 0) throw new IllegalStateException("broken"); return 1; });
        try {
            failing.get();
        } catch (ExecutionException e) {
            System.out.println(e.getMessage() + " | " + e.getCause().getMessage());
        }
        Future<String> slow = pool.submit(() -> { Thread.sleep(10000); return "never"; });
        try {
            slow.get(20, TimeUnit.MILLISECONDS);
        } catch (TimeoutException e) {
            System.out.println("timeout");
        }
        System.out.println(slow.cancel(true) + " " + slow.isCancelled() + " " + slow.isDone());
        try {
            slow.get();
        } catch (CancellationException e) {
            System.out.println("cancelled");
        }
        pool.shutdown();
        System.out.println(pool.awaitTermination(5, TimeUnit.SECONDS) + " " + pool.isTerminated() + " " + done);
        try {
            pool.submit(() -> 1);
        } catch (RejectedExecutionException e) {
            System.out.println("rejected");
        }

        ExecutorService single = Executors.newSingleThreadExecutor();
        List<Integer> order = new ArrayList<>();
        for (int i = 0; i < 20; i++) { int n = i; single.execute(() -> order.add(n)); }
        single.shutdown();
        single.awaitTermination(1, TimeUnit.MINUTES);
        System.out.println(order);

        ExecutorService cached = Executors.newCachedThreadPool();
        CountDownLatch latch = new CountDownLatch(5);
        for (int i = 0; i < 5; i++) cached.submit(() -> { latch.countDown(); latch.await(); return 0; });
        System.out.println(latch.await(5, TimeUnit.SECONDS) + " " + latch.getCount());
        System.out.println(cached.shutdownNow().size());

        // Splitting work.
        int[] a = new Random(5).ints(20000, 0, 1000000).toArray();
        long expected = 0;
        for (int x : a) expected += x;
        ForkJoinPool fork = new ForkJoinPool(3);
        System.out.println(fork.invoke(new Sum(a, 0, a.length)) == expected);
        System.out.println(ForkJoinPool.commonPool().invoke(new Sum(a, 0, a.length)) == expected);
        fork.invoke(new Sort(a, 0, a.length));
        boolean sorted = true;
        for (int i = 1; i < a.length; i++) sorted &= a[i - 1] <= a[i];
        System.out.println(sorted);
        fork.shutdown();

        // Results that lead to others.
        CompletableFuture<Integer> six = CompletableFuture.supplyAsync(() -> 6);
        CompletableFuture<Integer> seven = CompletableFuture.supplyAsync(() -> { sleep(10); return 7; });
        System.out.println(six.thenCombine(seven, (x, y) -> x * y).thenApply(x -> "answer " + x).get());
        CompletableFuture<Integer> bad = CompletableFuture.supplyAsync(() -> { if (six.join() == 6) throw new IllegalArgumentException("bad"); return 1; });
        System.out.println(bad.exceptionally(e -> { System.out.println(e); return -1; }).join());
        System.out.println(bad.thenApply(x -> x + 1).handle((x, e) -> x == null ? "failed: " + e.getMessage() : "fine").join());
        try {
            bad.join();
        } catch (CompletionException e) {
            System.out.println("join: " + e.getCause());
        }
        try {
            bad.get();
        } catch (ExecutionException e) {
            System.out.println("get: " + e.getCause());
        }
        System.out.println(six.thenCompose(x -> CompletableFuture.supplyAsync(() -> x + 0.5)).join());
        List<CompletableFuture<Integer>> many = IntStream.range(0, 20).mapToObj(i -> CompletableFuture.supplyAsync(() -> i * 2)).collect(Collectors.toList());
        CompletableFuture.allOf(many.get(0), many.get(1), six).join();
        System.out.println(many.stream().mapToInt(CompletableFuture::join).sum());
        StringBuffer seen = new StringBuffer();
        CompletableFuture<Void> end = six.thenAccept(x -> seen.append(x)).thenRun(() -> seen.append("!"));
        end.join();
        System.out.println(seen);
        CompletableFuture<String> manual = new CompletableFuture<>();
        System.out.println(manual.isDone() + " " + manual.getNow("not yet") + " " + manual.complete("now") + " " + manual.complete("again") + " " + manual.join());
        System.out.println(new CompletableFuture<String>().completeOnTimeout("late", 10, TimeUnit.MILLISECONDS).join());

        // Tasks at certain times.
        ScheduledExecutorService clock = Executors.newScheduledThreadPool(2);
        List<String> events = Collections.synchronizedList(new ArrayList<>());
        clock.schedule(() -> events.add("second"), 600, TimeUnit.MILLISECONDS);
        clock.schedule(() -> events.add("first"), 5, TimeUnit.MILLISECONDS);
        ScheduledFuture<Integer> value = clock.schedule(() -> 99, 900, TimeUnit.MILLISECONDS);
        System.out.println(value.get() + " " + events);
        CountDownLatch ticks = new CountDownLatch(4);
        clock.scheduleAtFixedRate(ticks::countDown, 0, 2, TimeUnit.MILLISECONDS);
        System.out.println(ticks.await(10, TimeUnit.SECONDS));
        clock.shutdown();
        System.out.println(clock.awaitTermination(10, TimeUnit.SECONDS));
    }

    static void sleep(int ms) {
        try { Thread.sleep(ms); } catch (InterruptedException e) { throw new RuntimeException(e); }
    }
}
