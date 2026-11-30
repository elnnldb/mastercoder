package lab00;

import mastercoder.Assert;
import java.util.HashSet;
import java.util.Objects;

/**
 * Lab 00-01 — equals & hashCode
 *
 * WHY: Broken equals/hashCode → lost HashMap/HashSet entries in production.
 * WORKED EXAMPLE: Point(1,2) equals Point(1,2); both land once in a HashSet.
 * HARD MODE: Wipe bodies; rebuild blind in 48h.
 */
public final class Lab00_01_EqualsHash {
  public static final class Point {
    private final int x;
    private final int y;

    public Point(int x, int y) {
      this.x = x;
      this.y = y;
    }

    @Override
    public boolean equals(Object o) {
      if (this == o) return true;
      if (!(o instanceof Point p)) return false;
      return x == p.x && y == p.y;
    }

    @Override
    public int hashCode() {
      return Objects.hash(x, y);
    }

    public int x() { return x; }
    public int y() { return y; }
  }

  public static void main(String[] args) {
    Point a = new Point(1, 2);
    Point b = new Point(1, 2);
    Point c = new Point(2, 1);
    Assert.isTrue(a.equals(b), "a==b content");
    Assert.isTrue(!a.equals(c), "a!=c");
    Assert.eq(a.hashCode(), b.hashCode());
    HashSet<Point> set = new HashSet<>();
    set.add(a);
    set.add(b);
    Assert.eq(1, set.size());
    Assert.ok("lab_00_01");
  }
}
