package lab13;

import mastercoder.Assert;

/**
 * Lab 13-02 — semver bump
 *
 * WHY: Wrong bumps break consumers; libraries need explicit rules.
 * WORKED EXAMPLE: bump(1,2,3,"major")=2.0.0; "patch"=1.2.4.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab13_02_SemverBump {
  public static String bump(int major, int minor, int patch, String kind) {
    return switch (kind) {
      case "major" -> (major + 1) + ".0.0";
      case "minor" -> major + "." + (minor + 1) + ".0";
      case "patch" -> major + "." + minor + "." + (patch + 1);
      default -> throw new IllegalArgumentException(kind);
    };
  }

  public static void main(String[] args) {
    Assert.eq("2.0.0", bump(1, 2, 3, "major"));
    Assert.eq("1.3.0", bump(1, 2, 3, "minor"));
    Assert.eq("1.2.4", bump(1, 2, 3, "patch"));
    Assert.ok("lab_13_02");
  }
}
