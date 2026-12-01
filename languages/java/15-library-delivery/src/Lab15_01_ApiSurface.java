package lab15;

import mastercoder.Assert;

/**
 * Lab 15-01 — minimal API surface
 *
 * WHY: Accidental public types become irreversible contracts.
 * WORKED EXAMPLE: Stats.of(1,2,3).mean()=2; impl details package-private.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab15_01_ApiSurface {
  /** Public facade — only this type is "exported". */
  public static final class Stats {
    private final double mean;

    private Stats(double mean) {
      this.mean = mean;
    }

    public static Stats of(double... values) {
      if (values.length == 0) throw new IllegalArgumentException("empty");
      return new Stats(Mean.compute(values));
    }

    public double mean() {
      return mean;
    }
  }

  /** Package-private helper — not part of API. */
  static final class Mean {
    static double compute(double[] values) {
      double sum = 0;
      for (double v : values) sum += v;
      return sum / values.length;
    }
  }

  public static void main(String[] args) {
    Assert.eq(2.0, Stats.of(1, 2, 3).mean(), 1e-9);
    Assert.fails(IllegalArgumentException.class, Stats::of);
    Assert.ok("lab_15_01");
  }
}
