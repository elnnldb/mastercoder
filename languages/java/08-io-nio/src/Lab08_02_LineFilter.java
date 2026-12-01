package lab08;

import mastercoder.Assert;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 08-02 — streaming line filter
 *
 * WHY: readAllLines on multi-GB logs OOMs; stream + filter bounds memory.
 * WORKED EXAMPLE: lines starting with ERR kept.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab08_02_LineFilter {
  public static List<String> filterPrefix(Path path, String prefix) throws Exception {
    List<String> out = new ArrayList<>();
    try (var lines = Files.lines(path, StandardCharsets.UTF_8)) {
      lines.filter(l -> l.startsWith(prefix)).forEach(out::add);
    }
    return List.copyOf(out);
  }

  public static void main(String[] args) throws Exception {
    Path dir = Files.createTempDirectory("lab08b");
    Path file = dir.resolve("app.log");
    Files.writeString(file, "INFO ok\nERR boom\nWARN x\nERR again\n", StandardCharsets.UTF_8);
    Assert.eq(List.of("ERR boom", "ERR again"), filterPrefix(file, "ERR"));
    Files.deleteIfExists(file);
    Files.deleteIfExists(dir);
    Assert.ok("lab_08_02");
  }
}
