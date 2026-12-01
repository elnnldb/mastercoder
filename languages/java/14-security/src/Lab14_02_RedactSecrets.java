package lab14;

import mastercoder.Assert;
import java.util.Locale;
import java.util.Map;
import java.util.stream.Collectors;

/**
 * Lab 14-02 — redact secrets from logs
 *
 * WHY: Tokens in logs → credential leak via log drains.
 * WORKED EXAMPLE: authorization/password/token values become *** .
 * HARD MODE: Wipe; rebuild blind.
 */
public final class Lab14_02_RedactSecrets {
  private static boolean sensitive(String key) {
    String k = key.toLowerCase(Locale.ROOT);
    return k.contains("password") || k.contains("token") || k.contains("authorization") || k.contains("secret");
  }

  public static Map<String, String> redact(Map<String, String> fields) {
    return fields.entrySet().stream()
        .collect(Collectors.toUnmodifiableMap(
            Map.Entry::getKey,
            e -> sensitive(e.getKey()) ? "***" : e.getValue()));
  }

  public static void main(String[] args) {
    Map<String, String> out = redact(Map.of(
        "user", "ada",
        "password", "hunter2",
        "Authorization", "Bearer abc"));
    Assert.eq("ada", out.get("user"));
    Assert.eq("***", out.get("password"));
    Assert.eq("***", out.get("Authorization"));
    Assert.ok("lab_14_02");
  }
}
