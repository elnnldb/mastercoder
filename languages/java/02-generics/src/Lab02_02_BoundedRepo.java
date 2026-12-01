package lab02;

import mastercoder.Assert;
import java.util.Comparator;
import java.util.List;

/**
 * Lab 02-02 — bounded generics
 *
 * WHY: Algorithms need Comparable bounds; wildcards need capture helpers.
 * WORKED EXAMPLE: max(List.of(3,1,2))=3; max(List.of("b","a"))="b".
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab02_02_BoundedRepo {
  public static <T extends Comparable<? super T>> T max(List<? extends T> items) {
    if (items.isEmpty()) throw new IllegalArgumentException("empty");
    T best = items.get(0);
    for (int i = 1; i < items.size(); i++) {
      T cur = items.get(i);
      if (cur.compareTo(best) > 0) best = cur;
    }
    return best;
  }

  public static <T> T maxBy(List<? extends T> items, Comparator<? super T> cmp) {
    if (items.isEmpty()) throw new IllegalArgumentException("empty");
    T best = items.get(0);
    for (int i = 1; i < items.size(); i++) {
      T cur = items.get(i);
      if (cmp.compare(cur, best) > 0) best = cur;
    }
    return best;
  }

  public static void main(String[] args) {
    Assert.eq(3, max(List.of(3, 1, 2)));
    Assert.eq("b", max(List.of("b", "a")));
    Assert.eq("aa", maxBy(List.of("a", "aa", "b"), Comparator.comparingInt(String::length)));
    Assert.fails(IllegalArgumentException.class, () -> max(List.of()));
    Assert.ok("lab_02_02");
  }
}
