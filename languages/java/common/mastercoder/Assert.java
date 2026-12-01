package mastercoder;

/** Tiny assert harness — no JUnit jar required. */
public final class Assert {
  private Assert() {}

  public static void eq(Object expected, Object actual) {
    if (expected == null ? actual != null : !expected.equals(actual)) {
      throw new AssertionError("expected=" + expected + " actual=" + actual);
    }
  }

  public static void eq(int expected, int actual) {
    if (expected != actual) {
      throw new AssertionError("expected=" + expected + " actual=" + actual);
    }
  }

  public static void eq(int expected, Integer actual) {
    if (actual == null || expected != actual) {
      throw new AssertionError("expected=" + expected + " actual=" + actual);
    }
  }

  public static void eq(double expected, double actual, double eps) {
    if (Math.abs(expected - actual) > eps) {
      throw new AssertionError("expected=" + expected + " actual=" + actual);
    }
  }

  public static void isTrue(boolean cond, String msg) {
    if (!cond) throw new AssertionError(msg);
  }

  public static void fails(Class<? extends Throwable> type, Runnable r) {
    try {
      r.run();
      throw new AssertionError("expected " + type.getSimpleName());
    } catch (Throwable t) {
      if (!type.isInstance(t)) {
        throw new AssertionError("expected " + type.getSimpleName() + " got " + t);
      }
    }
  }

  public static void ok(String lab) {
    System.out.println("OK " + lab);
  }
}
