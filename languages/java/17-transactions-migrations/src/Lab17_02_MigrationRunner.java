package lab17;

import mastercoder.Assert;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import java.util.function.Consumer;

/**
 * Lab 17-02 — versioned migration runner
 *
 * WHY: Schema changes must apply once, in order. A ledger of applied
 * versions prevents double-apply and skipped versions.
 * WORKED EXAMPLE: V1 then V2 apply; re-run is no-op; failing V3 leaves V1/V2.
 * HARD MODE: Wipe; rebuild blind. Add checksum of migration body.
 */
public final class Lab17_02_MigrationRunner {
  public record Migration(int version, String name, Consumer<Path> apply) {}

  public static final class MigrationRunner {
    private final Path dataDir;
    private final Path ledger;

    public MigrationRunner(Path dataDir) throws IOException {
      this.dataDir = dataDir;
      this.ledger = dataDir.resolve("schema_migrations");
      Files.createDirectories(dataDir);
      if (!Files.exists(ledger)) Files.writeString(ledger, "", StandardCharsets.UTF_8);
    }

    public Set<Integer> applied() throws IOException {
      Set<Integer> out = new LinkedHashSet<>();
      for (String line : Files.readAllLines(ledger, StandardCharsets.UTF_8)) {
        if (line.isBlank()) continue;
        out.add(Integer.parseInt(line.trim()));
      }
      return out;
    }

    public List<Integer> migrate(List<Migration> migrations) throws Exception {
      List<Migration> ordered = new ArrayList<>(migrations);
      ordered.sort(Comparator.comparingInt(Migration::version));
      Set<Integer> done = applied();
      List<Integer> ran = new ArrayList<>();
      int expect = done.isEmpty() ? ordered.isEmpty() ? 0 : ordered.get(0).version()
          : done.stream().mapToInt(Integer::intValue).max().orElse(0) + 1;

      for (Migration m : ordered) {
        if (done.contains(m.version())) continue;
        if (m.version() != expect && !done.isEmpty()) {
          throw new IllegalStateException(
              "expected version " + expect + " next, got " + m.version());
        }
        if (done.isEmpty()) expect = m.version();
        try {
          m.apply().accept(dataDir);
        } catch (RuntimeException e) {
          throw e;
        }
        append(m.version());
        done.add(m.version());
        ran.add(m.version());
        expect = m.version() + 1;
      }
      return ran;
    }

    private void append(int version) throws IOException {
      Files.writeString(
          ledger,
          version + "\n",
          StandardCharsets.UTF_8,
          java.nio.file.StandardOpenOption.APPEND);
    }
  }

  public static void main(String[] args) throws Exception {
    Path dir = Files.createTempDirectory("lab17mig");
    MigrationRunner runner = new MigrationRunner(dir);

    List<Migration> all = List.of(
        new Migration(1, "init", d -> {
          try {
            Files.writeString(d.resolve("app.txt"), "v1", StandardCharsets.UTF_8);
          } catch (IOException e) {
            throw new RuntimeException(e);
          }
        }),
        new Migration(2, "add", d -> {
          try {
            Files.writeString(d.resolve("app.txt"), "v2", StandardCharsets.UTF_8);
          } catch (IOException e) {
            throw new RuntimeException(e);
          }
        }),
        new Migration(3, "fail", d -> {
          throw new IllegalStateException("migrate fail");
        })
    );

    Assert.eq(List.of(1, 2), runner.migrate(all.subList(0, 2)));
    Assert.eq("v2", Files.readString(dir.resolve("app.txt"), StandardCharsets.UTF_8));
    Assert.eq(List.of(), runner.migrate(all.subList(0, 2))); // idempotent

    Assert.fails(IllegalStateException.class, () -> {
      try {
        runner.migrate(all);
      } catch (IllegalStateException e) {
        throw e;
      } catch (Exception e) {
        throw new RuntimeException(e);
      }
    });
    Assert.eq(Set.of(1, 2), runner.applied());
    Assert.eq("v2", Files.readString(dir.resolve("app.txt"), StandardCharsets.UTF_8));

    // cleanup
    Files.walk(dir).sorted(Comparator.reverseOrder()).forEach(p -> {
      try { Files.deleteIfExists(p); } catch (IOException ignored) {}
    });
    Assert.ok("lab_17_02");
  }
}
