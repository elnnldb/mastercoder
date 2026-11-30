package lab07;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 07-01 — TWR suppressed
 *
 * WHY: Close failures must not erase the primary exception.
 * WORKED EXAMPLE: boom() primary="work", suppressed contains "close".
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab07_01_TwrSuppressed {
  public static final class Probe implements AutoCloseable {
    private final String name;
    private final List<String> log;
    private final boolean failClose;

    public Probe(String name, List<String> log, boolean failClose) {
      this.name = name;
      this.log = log;
      this.failClose = failClose;
    }

    public void work(boolean fail) {
      log.add(name + ":work");
      if (fail) throw new IllegalStateException("work");
    }

    @Override
    public void close() {
      log.add(name + ":close");
      if (failClose) throw new IllegalStateException("close");
    }
  }

  public static IllegalStateException boom() {
    List<String> log = new ArrayList<>();
    try (Probe p = new Probe("p", log, true)) {
      p.work(true);
      return null;
    } catch (IllegalStateException e) {
      return e;
    }
  }

  public static void main(String[] args) {
    IllegalStateException e = boom();
    Assert.eq("work", e.getMessage());
    Assert.eq(1, e.getSuppressed().length);
    Assert.eq("close", e.getSuppressed()[0].getMessage());
    Assert.ok("lab_07_01");
  }
}
