package lab03;

import mastercoder.Assert;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Lab 03-01 — frequency map
 *
 * WHY: Counting with get/put races bugs; merge/compute are the correct API.
 * WORKED EXAMPLE: frequencies(["a","b","a"]) → {a=2,b=1} insertion order.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab03_01_FreqMap {
  public static Map<String, Integer> frequencies(List<String> words) {
    Map<String, Integer> m = new LinkedHashMap<>();
    for (String w : words) {
      m.merge(w, 1, Integer::sum);
    }
    return Map.copyOf(m);
  }

  public static int getOrZero(Map<String, Integer> m, String key) {
    return m.getOrDefault(key, 0);
  }

  public static void main(String[] args) {
    Map<String, Integer> f = frequencies(List.of("a", "b", "a"));
    Assert.eq(2, f.get("a"));
    Assert.eq(1, f.get("b"));
    Assert.eq(0, getOrZero(f, "z"));
    Assert.eq(List.copyOf(f.keySet()), List.of("a", "b"));
    Assert.fails(UnsupportedOperationException.class, () -> f.put("x", 1));
    Assert.ok("lab_03_01");
  }
}
