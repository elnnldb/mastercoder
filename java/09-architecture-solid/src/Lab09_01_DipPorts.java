package lab09;

import mastercoder.Assert;
import java.util.HashMap;
import java.util.Map;

/**
 * Lab 09-01 — DIP ports
 *
 * WHY: Domain tied to JDBC cannot be unit-tested or swapped.
 * WORKED EXAMPLE: TransferService moves 30 from a→b via InMemoryAccounts.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab09_01_DipPorts {
  public interface Accounts {
    int get(String id);
    void set(String id, int balance);
  }

  public static final class InMemoryAccounts implements Accounts {
    private final Map<String, Integer> bal = new HashMap<>();

    @Override
    public int get(String id) {
      return bal.getOrDefault(id, 0);
    }

    @Override
    public void set(String id, int balance) {
      bal.put(id, balance);
    }
  }

  public static final class TransferService {
    private final Accounts accounts;

    public TransferService(Accounts accounts) {
      this.accounts = accounts;
    }

    public void transfer(String from, String to, int amount) {
      if (amount <= 0) throw new IllegalArgumentException("amount");
      int src = accounts.get(from);
      if (src < amount) throw new IllegalStateException("insufficient");
      accounts.set(from, src - amount);
      accounts.set(to, accounts.get(to) + amount);
    }
  }

  public static void main(String[] args) {
    InMemoryAccounts acc = new InMemoryAccounts();
    acc.set("a", 100);
    acc.set("b", 0);
    new TransferService(acc).transfer("a", "b", 30);
    Assert.eq(70, acc.get("a"));
    Assert.eq(30, acc.get("b"));
    Assert.ok("lab_09_01");
  }
}
