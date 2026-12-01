package lab12;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;

/**
 * Lab 12-02 — settle batch
 *
 * WHY: One bad item must not discard successful siblings.
 * WORKED EXAMPLE: settle([1,0,2], 10/x) → ok=[10,5], err=[/0].
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab12_02_SettleBatch {
  public record Outcome<T>(List<T> ok, List<String> errors) {}

  public static <A, B> Outcome<B> settle(List<A> items, Function<A, B> fn) {
    List<B> ok = new ArrayList<>();
    List<String> errors = new ArrayList<>();
    for (A item : items) {
      try {
        ok.add(fn.apply(item));
      } catch (RuntimeException e) {
        errors.add(String.valueOf(item) + ":" + e.getMessage());
      }
    }
    return new Outcome<>(List.copyOf(ok), List.copyOf(errors));
  }

  public static void main(String[] args) {
    Outcome<Integer> o = settle(List.of(1, 0, 2), x -> 10 / x);
    Assert.eq(List.of(10, 5), o.ok());
    Assert.eq(1, o.errors().size());
    Assert.isTrue(o.errors().get(0).startsWith("0:"), "err");
    Assert.ok("lab_12_02");
  }
}
