package lab03;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;

/**
 * Lab 03-02 — safe removal while iterating
 *
 * WHY: for-each + remove → ConcurrentModificationException.
 * WORKED EXAMPLE: removeEven([1,2,3,4]) → [1,3].
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab03_02_SafeIterate {
  public static List<Integer> removeEven(List<Integer> input) {
    List<Integer> list = new ArrayList<>(input);
    Iterator<Integer> it = list.iterator();
    while (it.hasNext()) {
      if (it.next() % 2 == 0) it.remove();
    }
    return List.copyOf(list);
  }

  public static void main(String[] args) {
    Assert.eq(List.of(1, 3), removeEven(List.of(1, 2, 3, 4)));
    Assert.eq(List.of(), removeEven(List.of(2, 4)));
    Assert.eq(List.of(1, 3, 5), removeEven(List.of(1, 3, 5)));
    Assert.ok("lab_03_02");
  }
}
