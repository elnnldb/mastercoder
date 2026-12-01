package lab16;

import mastercoder.Assert;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.Supplier;

/**
 * Lab 16-01 — circuit breaker
 *
 * WHY: Retrying a dead dependency amplifies outages; a breaker fails fast
 * after a threshold, then probes recovery (half-open).
 * WORKED EXAMPLE: opens after 2 failures; rejects while open; half-open
 * success closes again.
 * HARD MODE: Wipe; rebuild blind. Add sliding window.
 */
public final class Lab16_01_CircuitBreaker {
  public enum State { CLOSED, OPEN, HALF_OPEN }

  public static final class OpenCircuitException extends RuntimeException {
    public OpenCircuitException() { super("circuit open"); }
  }

  public static final class CircuitBreaker {
    private final int failureThreshold;
    private final long openMillis;
    private final Supplier<Long> clock;
    private State state = State.CLOSED;
    private int failures;
    private long openedAt;

    public CircuitBreaker(int failureThreshold, long openMillis, Supplier<Long> clock) {
      if (failureThreshold < 1) throw new IllegalArgumentException("threshold");
      this.failureThreshold = failureThreshold;
      this.openMillis = openMillis;
      this.clock = clock;
    }

    public State state() {
      maybeHalfOpen();
      return state;
    }

    public <T> T call(Supplier<T> action) {
      maybeHalfOpen();
      if (state == State.OPEN) throw new OpenCircuitException();
      try {
        T result = action.get();
        onSuccess();
        return result;
      } catch (RuntimeException e) {
        onFailure();
        throw e;
      }
    }

    private void maybeHalfOpen() {
      if (state == State.OPEN && clock.get() - openedAt >= openMillis) {
        state = State.HALF_OPEN;
      }
    }

    private void onSuccess() {
      failures = 0;
      state = State.CLOSED;
    }

    private void onFailure() {
      failures++;
      if (state == State.HALF_OPEN || failures >= failureThreshold) {
        state = State.OPEN;
        openedAt = clock.get();
      }
    }
  }

  public static void main(String[] args) {
    AtomicInteger now = new AtomicInteger(0);
    CircuitBreaker cb = new CircuitBreaker(2, 100, () -> (long) now.get());

    Assert.fails(IllegalStateException.class, () ->
        cb.call(() -> { throw new IllegalStateException("boom"); }));
    Assert.eq(State.CLOSED, cb.state());
    Assert.fails(IllegalStateException.class, () ->
        cb.call(() -> { throw new IllegalStateException("boom"); }));
    Assert.eq(State.OPEN, cb.state());

    Assert.fails(OpenCircuitException.class, () -> cb.call(() -> "x"));

    now.addAndGet(100);
    Assert.eq(State.HALF_OPEN, cb.state());
    Assert.eq("ok", cb.call(() -> "ok"));
    Assert.eq(State.CLOSED, cb.state());
    Assert.ok("lab_16_01");
  }
}
