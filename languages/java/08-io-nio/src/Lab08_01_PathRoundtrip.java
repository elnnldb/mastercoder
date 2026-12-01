package lab08;

import mastercoder.Assert;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

/**
 * Lab 08-01 — Path UTF-8 round-trip
 *
 * WHY: Default charset differs by OS/JVM → silent corruption.
 * WORKED EXAMPLE: write/read "café" survives.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab08_01_PathRoundtrip {
  public static void writeUtf8(Path path, String text) throws Exception {
    Files.writeString(path, text, StandardCharsets.UTF_8);
  }

  public static String readUtf8(Path path) throws Exception {
    return Files.readString(path, StandardCharsets.UTF_8);
  }

  public static void main(String[] args) throws Exception {
    Path dir = Files.createTempDirectory("lab08");
    Path file = dir.resolve("note.txt");
    writeUtf8(file, "café");
    Assert.eq("café", readUtf8(file));
    Files.deleteIfExists(file);
    Files.deleteIfExists(dir);
    Assert.ok("lab_08_01");
  }
}
