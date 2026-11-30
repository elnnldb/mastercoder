package lab01;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 01-02 — composition
 *
 * WHY: Inheritance couples lifecycles; composition keeps policies swappable.
 * WORKED EXAMPLE: AuditedStore.put("a",1) records "put:a" then returns 1.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab01_02_Composition {
  public interface Store {
    int put(String key, int value);
    int get(String key);
  }

  public static final class MemoryStore implements Store {
    private final java.util.Map<String, Integer> map = new java.util.HashMap<>();

    @Override
    public int put(String key, int value) {
      map.put(key, value);
      return value;
    }

    @Override
    public int get(String key) {
      Integer v = map.get(key);
      if (v == null) throw new IllegalArgumentException("missing " + key);
      return v;
    }
  }

  /** Decorator: logs operations without subclassing MemoryStore. */
  public static final class AuditedStore implements Store {
    private final Store inner;
    private final List<String> audit = new ArrayList<>();

    public AuditedStore(Store inner) {
      this.inner = inner;
    }

    public List<String> audit() {
      return List.copyOf(audit);
    }

    @Override
    public int put(String key, int value) {
      audit.add("put:" + key);
      return inner.put(key, value);
    }

    @Override
    public int get(String key) {
      audit.add("get:" + key);
      return inner.get(key);
    }
  }

  public static void main(String[] args) {
    AuditedStore s = new AuditedStore(new MemoryStore());
    Assert.eq(1, s.put("a", 1));
    Assert.eq(1, s.get("a"));
    Assert.eq(List.of("put:a", "get:a"), s.audit());
    Assert.ok("lab_01_02");
  }
}
