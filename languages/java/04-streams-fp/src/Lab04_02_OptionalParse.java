package lab04;

import mastercoder.Assert;
import java.util.Optional;

/**
 * Lab 04-02 — Optional parse
 *
 * WHY: null returns force NPE hunts; Optional makes absence explicit at boundaries.
 * WORKED EXAMPLE: parsePositive("3")=3; parsePositive("-1") empty; orDefault("x",0)=0.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab04_02_OptionalParse {
  public static Optional<Integer> parsePositive(String raw) {
    if (raw == null || raw.isBlank()) return Optional.empty();
    try {
      int n = Integer.parseInt(raw.trim());
      return n > 0 ? Optional.of(n) : Optional.empty();
    } catch (NumberFormatException e) {
      return Optional.empty();
    }
  }

  public static int orDefault(String raw, int fallback) {
    return parsePositive(raw).orElse(fallback);
  }

  public static int requirePositive(String raw) {
    return parsePositive(raw).orElseThrow(() -> new IllegalArgumentException("bad: " + raw));
  }

  public static void main(String[] args) {
    Assert.eq(3, parsePositive("3").orElse(-1));
    Assert.isTrue(parsePositive("-1").isEmpty(), "neg");
    Assert.isTrue(parsePositive("x").isEmpty(), "bad");
    Assert.eq(0, orDefault("x", 0));
    Assert.eq(5, requirePositive("5"));
    Assert.fails(IllegalArgumentException.class, () -> requirePositive("0"));
    Assert.ok("lab_04_02");
  }
}
