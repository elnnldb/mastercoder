package lab11;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;

/**
 * Lab 11-02 — fake port
 *
 * WHY: Hitting real email/SMS in unit tests is slow and flaky.
 * WORKED EXAMPLE: Notifier records messages; OrderService uses the fake.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab11_02_FakePort {
  public interface Mailer {
    void send(String to, String body);
  }

  public static final class FakeMailer implements Mailer {
    final List<String> sent = new ArrayList<>();

    @Override
    public void send(String to, String body) {
      sent.add(to + ":" + body);
    }
  }

  public static final class OrderService {
    private final Mailer mailer;

    public OrderService(Mailer mailer) {
      this.mailer = mailer;
    }

    public void place(String email, String item) {
      mailer.send(email, "ordered:" + item);
    }
  }

  public static void main(String[] args) {
    FakeMailer fake = new FakeMailer();
    new OrderService(fake).place("a@b.c", "book");
    Assert.eq(List.of("a@b.c:ordered:book"), fake.sent);
    Assert.ok("lab_11_02");
  }
}
