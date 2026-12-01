package lab09;

import mastercoder.Assert;

/**
 * Lab 09-02 — OCP strategy
 *
 * WHY: if/else discount types force edits for every new policy.
 * WORKED EXAMPLE: percent(10) on 200=180; none keeps 200.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab09_02_OcpStrategy {
  public interface Discount {
    int apply(int amountCents);
  }

  public static final class NoDiscount implements Discount {
    @Override
    public int apply(int amountCents) {
      return amountCents;
    }
  }

  public static final class PercentOff implements Discount {
    private final int percent;

    public PercentOff(int percent) {
      this.percent = percent;
    }

    @Override
    public int apply(int amountCents) {
      return amountCents - (amountCents * percent / 100);
    }
  }

  public static int checkout(int amountCents, Discount discount) {
    return discount.apply(amountCents);
  }

  public static void main(String[] args) {
    Assert.eq(200, checkout(200, new NoDiscount()));
    Assert.eq(180, checkout(200, new PercentOff(10)));
    Assert.ok("lab_09_02");
  }
}
