package lab05;

import mastercoder.Assert;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/**
 * Lab 05-01 — atomic counter
 *
 * WHY: ++ on int from many threads loses updates.
 * WORKED EXAMPLE: 8 threads × 1000 increments → 8000.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab05_01_AtomicCounter {
  public static final class Counter {
    private final AtomicInteger value = new AtomicInteger();

    public void inc() {
      value.incrementAndGet();
    }

    public int get() {
      return value.get();
    }
  }

  public static int runParallel(int threads, int perThread) throws InterruptedException {
    Counter c = new Counter();
    ExecutorService pool = Executors.newFixedThreadPool(threads);
    CountDownLatch start = new CountDownLatch(1);
    CountDownLatch done = new CountDownLatch(threads);
    for (int t = 0; t < threads; t++) {
      pool.execute(() -> {
        try {
          start.await();
          for (int i = 0; i < perThread; i++) c.inc();
        } catch (InterruptedException e) {
          Thread.currentThread().interrupt();
        } finally {
          done.countDown();
        }
      });
    }
    start.countDown();
    done.await(5, TimeUnit.SECONDS);
    pool.shutdown();
    pool.awaitTermination(5, TimeUnit.SECONDS);
    return c.get();
  }

  public static void main(String[] args) throws Exception {
    Assert.eq(8000, runParallel(8, 1000));
    Assert.ok("lab_05_01");
  }
}
