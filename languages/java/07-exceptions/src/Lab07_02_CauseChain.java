package lab07;

import mastercoder.Assert;

/**
 * Lab 07-02 — cause chains
 *
 * WHY: Losing causes makes production debugging guesswork.
 * WORKED EXAMPLE: parseInt("x") → DomainException cause NumberFormatException.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab07_02_CauseChain {
  public static final class DomainException extends RuntimeException {
    public DomainException(String msg, Throwable cause) {
      super(msg, cause);
    }
  }

  public static int parseInt(String raw) {
    try {
      return Integer.parseInt(raw);
    } catch (NumberFormatException e) {
      throw new DomainException("invalid int: " + raw, e);
    }
  }

  public static void main(String[] args) {
    Assert.eq(7, parseInt("7"));
    try {
      parseInt("x");
      throw new AssertionError("expected");
    } catch (DomainException e) {
      Assert.eq("invalid int: x", e.getMessage());
      Assert.isTrue(e.getCause() instanceof NumberFormatException, "cause");
    }
    Assert.ok("lab_07_02");
  }
}
