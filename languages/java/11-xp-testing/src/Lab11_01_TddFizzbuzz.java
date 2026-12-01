package lab11;

import mastercoder.Assert;

/**
 * Lab 11-01 — TDD FizzBuzz (reference after red-green)
 *
 * WHY: Practice red-green-refactor with a tiny pure function.
 * WORKED EXAMPLE: 1,2,Fizz,4,Buzz,...,FizzBuzz at 15.
 * HARD MODE: Wipe; rebuild blind with tests first.
 */
public final class Lab11_01_TddFizzbuzz {
  public static String fizzBuzz(int n) {
    if (n % 15 == 0) return "FizzBuzz";
    if (n % 3 == 0) return "Fizz";
    if (n % 5 == 0) return "Buzz";
    return Integer.toString(n);
  }

  public static void main(String[] args) {
    Assert.eq("1", fizzBuzz(1));
    Assert.eq("Fizz", fizzBuzz(3));
    Assert.eq("Buzz", fizzBuzz(5));
    Assert.eq("FizzBuzz", fizzBuzz(15));
    Assert.ok("lab_11_01");
  }
}
