package lab16;

import mastercoder.Assert;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;

/**
 * Lab 16-03 — call timeout
 *
 * WHY: Unbounded remote calls hang request threads forever.
 * WORKED EXAMPLE: withTimeout short work succeeds; slow work → TimeoutException
 * and interrupt attempted.
 * HARD MODE: Wipe; rebuild blind. Integrate with circuit breaker.
 */
public final class Lab16_03_Timeout {
  public static final class CallTimeoutException extends RuntimeException {
    public CallTimeoutException(Throwable cause) {
      super("call timed out", cause);
    }
  }

  public static <T> T withTimeout(long timeoutMs, Callable<T> action) {
    if (timeoutMs < 1) throw new IllegalArgumentException("timeoutMs");
    ExecutorService one = Executors.newSingleThreadExecutor();
    Future<T> future = one.submit(action);
    try {
      return future.get(timeoutMs, TimeUnit.MILLISECONDS);
    } catch (TimeoutException e) {
      future.cancel(true);
      throw new CallTimeoutException(e);
    } catch (ExecutionException e) {
      Throwable c = e.getCause();
      if (c instanceof RuntimeException re) throw re;
      if (c instanceof Error err) throw err;
      throw new RuntimeException(c);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
      throw new RuntimeException(e);
    } finally {
      one.shutdownNow();
    }
  }

  public static void main(String[] args) {
    Assert.eq("ok", withTimeout(200, () -> {
      Thread.sleep(20);
      return "ok";
    }));

    Assert.fails(CallTimeoutException.class, () ->
        withTimeout(30, () -> {
          Thread.sleep(500);
          return "late";
        }));
    Assert.ok("lab_16_03");
  }
}
