package lab12;

import mastercoder.Assert;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Supplier;

/**
 * Lab 12-01 — retry with budget
 *
 * WHY: Infinite retry melts dependencies; no budget = hanging requests.
 * WORKED EXAMPLE: flaky succeeds on 3rd try within maxAttempts=3.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab12_01_RetryJitter {
  public static <T> T retry(int maxAttempts, Supplier<T> action) {
    if (maxAttempts < 1) throw new IllegalArgumentException("maxAttempts");
    RuntimeException last = null;
    for (int i = 0; i < maxAttempts; i++) {
      try {
        return action.get();
      } catch (RuntimeException e) {
        last = e;
      }
    }
    throw last;
  }

  public static void main(String[] args) {
    AtomicInteger n = new AtomicInteger();
    String ok = retry(3, () -> {
      if (n.incrementAndGet() < 3) throw new IllegalStateException("flaky");
      return "ok";
    });
    Assert.eq("ok", ok);
    Assert.eq(3, n.get());
    AtomicInteger m = new AtomicInteger();
    Assert.fails(IllegalStateException.class, () -> retry(2, () -> {
      m.incrementAndGet();
      throw new IllegalStateException("nope");
    }));
    Assert.eq(2, m.get());
    Assert.ok("lab_12_01");
  }
}
