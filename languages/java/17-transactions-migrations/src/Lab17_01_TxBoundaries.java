package lab17;

import mastercoder.Assert;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import java.util.function.Consumer;

/**
 * Lab 17-01 — file-backed transaction boundaries
 *
 * WHY: Multi-key updates without a tx leave partial state after mid-flight
 * failure. A simple journal + commit/rollback teaches the contract.
 * WORKED EXAMPLE: put a,b in tx → commit durable; failing tx rolls back.
 * HARD MODE: Wipe; rebuild blind. Add nested savepoints.
 */
public final class Lab17_01_TxBoundaries {
  public static final class Store {
    private final Path file;
    private Map<String, String> data = new HashMap<>();

    public Store(Path file) throws IOException {
      this.file = file;
      if (Files.exists(file)) load();
      else persist();
    }

    public String get(String key) {
      return data.get(key);
    }

    public void put(String key, String value) {
      data.put(key, value);
    }

    public void inTransaction(Consumer<Store> work) throws Exception {
      Map<String, String> snapshot = new HashMap<>(data);
      try {
        work.accept(this);
        persist();
      } catch (RuntimeException | IOException e) {
        data = snapshot;
        persist();
        throw e;
      } catch (Exception e) {
        data = snapshot;
        persist();
        throw e;
      }
    }

    private void load() throws IOException {
      data.clear();
      for (String line : Files.readAllLines(file, StandardCharsets.UTF_8)) {
        if (line.isBlank()) continue;
        int i = line.indexOf('=');
        if (i < 0) throw new IOException("bad line: " + line);
        data.put(line.substring(0, i), line.substring(i + 1));
      }
    }

    private void persist() throws IOException {
      StringBuilder sb = new StringBuilder();
      data.entrySet().stream()
          .sorted(Map.Entry.comparingByKey())
          .forEach(e -> sb.append(e.getKey()).append('=').append(e.getValue()).append('\n'));
      Files.writeString(file, sb.toString(), StandardCharsets.UTF_8);
    }
  }

  public static void main(String[] args) throws Exception {
    Path dir = Files.createTempDirectory("lab17tx");
    Path file = dir.resolve("kv.db");
    Store store = new Store(file);

    store.inTransaction(s -> {
      s.put("a", "1");
      s.put("b", "2");
    });
    Assert.eq("1", store.get("a"));
    Assert.eq("2", store.get("b"));

    Store reopened = new Store(file);
    Assert.eq("1", reopened.get("a"));

    Assert.fails(IllegalStateException.class, () -> {
      try {
        reopened.inTransaction(s -> {
          s.put("a", "X");
          throw new IllegalStateException("boom");
        });
      } catch (IllegalStateException e) {
        throw e;
      } catch (Exception e) {
        throw new RuntimeException(e);
      }
    });
    Assert.eq("1", reopened.get("a"));
    Assert.eq("1", new Store(file).get("a"));

    Files.deleteIfExists(file);
    Files.deleteIfExists(dir);
    Assert.ok("lab_17_01");
  }
}
