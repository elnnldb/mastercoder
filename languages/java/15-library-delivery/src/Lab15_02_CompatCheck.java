package lab15;

import mastercoder.Assert;
import java.util.Set;

/**
 * Lab 15-02 — public API compat check
 *
 * WHY: CI should fail if exported names disappear.
 * WORKED EXAMPLE: missing("A","B") vs ("A") → ["B"].
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab15_02_CompatCheck {
  public static Set<String> missing(Set<String> previous, Set<String> current) {
    return previous.stream().filter(n -> !current.contains(n)).collect(java.util.stream.Collectors.toUnmodifiableSet());
  }

  public static boolean isCompatible(Set<String> previous, Set<String> current) {
    return missing(previous, current).isEmpty();
  }

  public static void main(String[] args) {
    Assert.isTrue(isCompatible(Set.of("A", "B"), Set.of("A", "B", "C")), "add ok");
    Assert.eq(Set.of("B"), missing(Set.of("A", "B"), Set.of("A")));
    Assert.isTrue(!isCompatible(Set.of("A", "B"), Set.of("A")), "drop breaks");
    Assert.ok("lab_15_02");
  }
}
