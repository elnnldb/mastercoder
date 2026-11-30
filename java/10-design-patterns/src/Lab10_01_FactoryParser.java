package lab10;

import mastercoder.Assert;

/**
 * Lab 10-01 — factory of parsers
 *
 * WHY: switch-on-format in callers duplicates and grows forever.
 * WORKED EXAMPLE: forKind("json").parse("x") length; "xml" different.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab10_01_FactoryParser {
  public interface Parser {
    int parse(String raw);
  }

  public static Parser forKind(String kind) {
    return switch (kind) {
      case "json" -> raw -> raw == null ? 0 : raw.length();
      case "xml" -> raw -> raw == null ? 0 : raw.trim().length();
      default -> throw new IllegalArgumentException("kind " + kind);
    };
  }

  public static void main(String[] args) {
    Assert.eq(5, forKind("json").parse("abcde"));
    Assert.eq(3, forKind("xml").parse("  hey "));
    Assert.fails(IllegalArgumentException.class, () -> forKind("yaml"));
    Assert.ok("lab_10_01");
  }
}
