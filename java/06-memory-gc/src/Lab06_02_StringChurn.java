package lab06;

import mastercoder.Assert;

/**
 * Lab 06-02 — StringBuilder vs concat churn
 *
 * WHY: Hot-path string + creates many temporaries → GC thrash.
 * WORKED EXAMPLE: joinCsv(["a","b","c"])="a,b,c".
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab06_02_StringChurn {
  public static String joinCsv(String[] parts) {
    if (parts.length == 0) return "";
    StringBuilder sb = new StringBuilder(parts[0]);
    for (int i = 1; i < parts.length; i++) {
      sb.append(',').append(parts[i]);
    }
    return sb.toString();
  }

  public static int estimateTempsNaive(int n) {
    // Naive a+b+c creates ~n-1 intermediate Strings for n parts.
    return Math.max(0, n - 1);
  }

  public static void main(String[] args) {
    Assert.eq("a,b,c", joinCsv(new String[] {"a", "b", "c"}));
    Assert.eq("", joinCsv(new String[] {}));
    Assert.eq(2, estimateTempsNaive(3));
    Assert.ok("lab_06_02");
  }
}
