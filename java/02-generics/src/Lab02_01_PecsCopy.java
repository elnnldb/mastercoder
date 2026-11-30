package lab02;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 02-01 — PECS copy
 *
 * WHY: Wrong variance → cannot pass List<Integer> where List<Number> expected.
 * WORKED EXAMPLE: copy(List.of(1,2), dest) fills dest with 1,2.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab02_01_PecsCopy {
  /** Copy from a producer of T into a consumer of T. */
  public static <T> void copy(List<? extends T> src, List<? super T> dest) {
    for (T item : src) {
      dest.add(item);
    }
  }

  public static void main(String[] args) {
    List<Integer> src = List.of(1, 2, 3);
    List<Number> dest = new ArrayList<>();
    copy(src, dest);
    Assert.eq(3, dest.size());
    Assert.eq(1, dest.get(0));
    Assert.ok("lab_02_01");
  }
}
