package lab14;

import mastercoder.Assert;
import java.nio.file.Path;

/**
 * Lab 14-01 — path jail
 *
 * WHY: ../../etc/passwd via user path segments.
 * WORKED EXAMPLE: resolveUnder(/app, "x.txt") ok; "../secret" rejected.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab14_01_PathJail {
  public static Path resolveUnder(Path root, String userRelative) {
    Path base = root.toAbsolutePath().normalize();
    Path resolved = base.resolve(userRelative).normalize();
    if (!resolved.startsWith(base)) {
      throw new SecurityException("path escapes root: " + userRelative);
    }
    return resolved;
  }

  public static void main(String[] args) {
    Path root = Path.of("/app/data");
    Assert.eq(Path.of("/app/data/x.txt"), resolveUnder(root, "x.txt"));
    Assert.fails(SecurityException.class, () -> resolveUnder(root, "../secret"));
    Assert.fails(SecurityException.class, () -> resolveUnder(root, "a/../../etc/passwd"));
    Assert.ok("lab_14_01");
  }
}
