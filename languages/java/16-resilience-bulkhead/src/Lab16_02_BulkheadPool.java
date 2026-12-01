package lab16;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Function;

/**
 * Lab 16-02 — bulkhead / bounded pool
 *
 * WHY: One slow dependency can exhaust threads for the whole process.
 * A bulkhead bounds in-flight calls per dependency.
 * WORKED EXAMPLE: maxConcurrent=2; third call rejected; mapParallel bounded.
 * HARD MODE: Wipe; rebuild blind. Add queue with timeout.
 */
public final class Lab16_02_BulkheadPool {
  public static final class BulkheadRejectedException extends RuntimeException {
    public BulkheadRejectedException() { super("bulkhead full"); }
  }

  public static final class Bulkhead {
    private final Semaphore permits;

    public Bulkhead(int maxConcurrent) {
      if (maxConcurrent < 1) throw new IllegalArgumentException("maxConcurrent");
      this.permits = new Semaphore(maxConcurrent, true);
    }

    public <T> T execute(Callable<T> action) throws Exception {
      if (!permits.tryAcquire()) throw new BulkheadRejectedException();
      try {
        return action.call();
      } finally {
        permits.release();
      }
    }

    public int available() {
      return permits.availablePermits();
    }
  }

  public static <T, R> List<R> mapParallel(List<T> input, Function<T, R> fn, int threads)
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
    Bulkhead bh = new Bulkhead(2);
    AtomicInteger inFlight = new AtomicInteger();
    AtomicInteger peak = new AtomicInteger();

    ExecutorService pool = Executors.newFixedThreadPool(4);
    List<Future<?>> futures = new ArrayList<>();
    for (int i = 0; i < 2; i++) {
      futures.add(pool.submit(() -> {
        try {
          bh.execute(() -> {
            int n = inFlight.incrementAndGet();
            peak.updateAndGet(p -> Math.max(p, n));
            Thread.sleep(80);
            inFlight.decrementAndGet();
            return null;
          });
        } catch (Exception e) {
          throw new RuntimeException(e);
        }
      }));
    }
    Thread.sleep(20);
    Assert.fails(BulkheadRejectedException.class, () -> {
      try {
        bh.execute(() -> "nope");
      } catch (BulkheadRejectedException e) {
        throw e;
      } catch (Exception e) {
        throw new RuntimeException(e);
      }
    });
    for (Future<?> f : futures) f.get(2, TimeUnit.SECONDS);
    pool.shutdownNow();
    Assert.isTrue(peak.get() <= 2, "peak=" + peak.get());
    Assert.eq(2, bh.available());

    Assert.eq(List.of(1, 4, 9), mapParallel(List.of(1, 2, 3), x -> x * x, 2));
    Assert.ok("lab_16_02");
  }
}
