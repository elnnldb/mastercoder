package lab05;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;

/**
 * Lab 05-02 — bounded pool map
 *
 * WHY: Unbounded pools OOM under spike traffic.
 * WORKED EXAMPLE: mapParallel([1,2,3], x->x*x, 2) → [1,4,9].
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab05_02_BoundedPool {
  public static <T, R> List<R> mapParallel(List<T> input, java.util.function.Function<T, R> fn, int threads)
      throws Exception {
    ExecutorService pool = Executors.newFixedThreadPool(Math.max(1, threads));
    try {
      List<Callable<R>> tasks = new ArrayList<>();
      for (T item : input) {
        tasks.add(() -> fn.apply(item));
      }
      List<Future<R>> futures = pool.invokeAll(tasks);
      List<R> out = new ArrayList<>(futures.size());
      for (Future<R> f : futures) {
        out.add(f.get(5, TimeUnit.SECONDS));
      }
      return List.copyOf(out);
    } finally {
      pool.shutdownNow();
    }
  }

  public static void main(String[] args) throws Exception {
    Assert.eq(List.of(1, 4, 9), mapParallel(List.of(1, 2, 3), x -> x * x, 2));
    Assert.ok("lab_05_02");
  }
}
