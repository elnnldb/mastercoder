package lab00;

import mastercoder.Assert;

/**
 * Lab 00-02 — boxing & identity
 *
 * WHY: Autoboxing + Integer cache (−128..127) makes `==` look correct in tests, fail in prod.
 * WORKED EXAMPLE: boxedEq(127,127)=true via equals; identityEq outside cache is false.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab00_02_BoxingIdentity {
  /** Content equality for boxed ints (null-safe). */
  public static boolean boxedEq(Integer a, Integer b) {
    return ObjectsEq(a, b);
  }

  private static boolean ObjectsEq(Integer a, Integer b) {
    return a == null ? b == null : a.equals(b);
  }

  /** Demonstrate identity vs equality for values outside the Integer cache. */
  public static boolean identityEqOutsideCache() {
    Integer a = Integer.valueOf(1000);
    Integer b = Integer.valueOf(1000);
    return a == b; // false: distinct objects
  }

  public static boolean contentEqOutsideCache() {
    Integer a = Integer.valueOf(1000);
    Integer b = Integer.valueOf(1000);
    return a.equals(b);
  }

  public static void main(String[] args) {
    Assert.isTrue(boxedEq(42, 42), "42");
    Assert.isTrue(boxedEq(null, null), "null");
    Assert.isTrue(!boxedEq(1, null), "1 vs null");
    Assert.isTrue(!identityEqOutsideCache(), "identity outside cache");
    Assert.isTrue(contentEqOutsideCache(), "content outside cache");
    // Inside cache, == may be true — never rely on it.
    Integer x = 127;
    Integer y = 127;
    Assert.isTrue(x.equals(y), "cache content");
    Assert.ok("lab_00_02");
  }
}
