package lab01;

import mastercoder.Assert;

/**
 * Lab 01-01 — sealed shapes
 *
 * WHY: Open hierarchies force instanceof soup; sealed + switch is exhaustive.
 * WORKED EXAMPLE: area(Circle(2))≈12.566; area(Rect(3,4))=12.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab01_01_SealedShapes {
  public sealed interface Shape permits Circle, Rect {}
  public record Circle(double r) implements Shape {}
  public record Rect(double w, double h) implements Shape {}

  public static double area(Shape s) {
    return switch (s) {
      case Circle c -> Math.PI * c.r() * c.r();
      case Rect r -> r.w() * r.h();
    };
  }

  public static void main(String[] args) {
    Assert.eq(Math.PI * 4, area(new Circle(2)), 1e-9);
    Assert.eq(12.0, area(new Rect(3, 4)), 1e-9);
    Assert.ok("lab_01_01");
  }
}
