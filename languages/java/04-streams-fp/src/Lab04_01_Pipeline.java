package lab04;

import mastercoder.Assert;
import java.util.List;
import java.util.stream.Collectors;

/**
 * Lab 04-01 — stream pipeline
 *
 * WHY: Imperative filters hide intent; pipelines declare what, not how.
 * WORKED EXAMPLE: sumEvenSquares([1,2,3,4])=20; words longer than 3 uppercased.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab04_01_Pipeline {
  public static int sumEvenSquares(List<Integer> xs) {
    return xs.stream()
        .filter(n -> n % 2 == 0)
        .mapToInt(n -> n * n)
        .sum();
  }

  public static List<String> longUpper(List<String> words, int minLen) {
    return words.stream()
        .filter(w -> w.length() > minLen)
        .map(String::toUpperCase)
        .collect(Collectors.toList());
  }

  public static void main(String[] args) {
    Assert.eq(20, sumEvenSquares(List.of(1, 2, 3, 4)));
    Assert.eq(List.of("ABCD", "EFGH"), longUpper(List.of("ab", "abcd", "efgh"), 3));
    Assert.ok("lab_04_01");
  }
}
