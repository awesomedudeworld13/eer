// style: class
import java.util.*;
import java.util.concurrent.*;
import java.util.stream.*;

public class Main {
    public static void main(String[] args) throws Exception {
        ExecutorService pool = Executors.newFixedThreadPool(2);
        Future<?> plain = pool.submit(() -> System.out.println("ran"));
        System.out.println(plain.get());
        List<Future<?>> all = new ArrayList<>();
        for (int i = 0; i < 3; i++) all.add(pool.submit(() -> {}));
        for (Future<?> f : all) System.out.println(f.get());
        pool.shutdown();
        List<CompletableFuture<Integer>> many = IntStream.range(0, 20).mapToObj(i -> CompletableFuture.supplyAsync(() -> i * 2)).toList();
        CompletableFuture.allOf(many.toArray(new CompletableFuture[0])).join();
        System.out.println(many.stream().mapToInt(CompletableFuture::join).sum());
    }
}
