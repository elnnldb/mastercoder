package lab06;

import mastercoder.Assert;
import java.lang.ref.WeakReference;
import java.util.WeakHashMap;

/**
 * Lab 06-01 — weak canonical cache
 *
 * WHY: Strong caches pin memory forever; WeakHashMap lets unused keys GC.
 * WORKED EXAMPLE: intern("a")==intern("a") identity while strongly reachable.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab06_01_InternCache {
  public static final class SymbolTable {
    private final WeakHashMap<String, WeakReference<String>> map = new WeakHashMap<>();

    public synchronized String intern(String s) {
      WeakReference<String> ref = map.get(s);
      String existing = ref == null ? null : ref.get();
      if (existing != null) return existing;
      // Canonicalize: store the key as the canonical instance.
      map.put(s, new WeakReference<>(s));
      return s;
    }

    public synchronized int size() {
      return map.size();
    }
  }

  public static void main(String[] args) {
    SymbolTable t = new SymbolTable();
    String a = new String("alpha");
    String b = new String("alpha");
    String ia = t.intern(a);
    String ib = t.intern(b);
    Assert.isTrue(ia == a, "first wins");
    Assert.isTrue(ia == ib, "canonical");
    Assert.eq(1, t.size());
    Assert.ok("lab_06_01");
  }
}
