package lab10;

import mastercoder.Assert;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;

/**
 * Lab 10-02 — observer bus
 *
 * WHY: Hard-wiring listeners couples modules; bus + unsubscribe prevents leaks.
 * WORKED EXAMPLE: subscribe, publish "ping", see it; unsubscribe stops delivery.
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab10_02_ObserverBus {
  public static final class Bus {
    private final List<Consumer<String>> listeners = new ArrayList<>();

    public AutoCloseable subscribe(Consumer<String> listener) {
      listeners.add(listener);
      return () -> listeners.remove(listener);
    }

    public void publish(String event) {
      for (Consumer<String> l : List.copyOf(listeners)) {
        l.accept(event);
      }
    }
  }

  public static void main(String[] args) throws Exception {
    Bus bus = new Bus();
    List<String> got = new ArrayList<>();
    AutoCloseable sub = bus.subscribe(got::add);
    bus.publish("ping");
    Assert.eq(List.of("ping"), got);
    sub.close();
    bus.publish("pong");
    Assert.eq(List.of("ping"), got);
    Assert.ok("lab_10_02");
  }
}
