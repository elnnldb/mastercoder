package lab13;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 13-01 — classpath order model
 *
 * WHY: Duplicate classes → silent wrong version loaded (first wins).
 * WORKED EXAMPLE: resolve(["a:1","b:1","a:2"]) keeps first a:1.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab13_01_ClasspathOrder {
  /** First declaration of each artifact id wins (simplified). */
  public static List<String> resolve(List<String> entries) {
    List<String> out = new ArrayList<>();
    List<String> seen = new ArrayList<>();
    for (String e : entries) {
      String id = e.split(":")[0];
      if (!seen.contains(id)) {
        seen.add(id);
        out.add(e);
      }
    }
    return List.copyOf(out);
  }

  public static void main(String[] args) {
    Assert.eq(List.of("a:1", "b:1"), resolve(List.of("a:1", "b:1", "a:2")));
    Assert.ok("lab_13_01");
  }
}
