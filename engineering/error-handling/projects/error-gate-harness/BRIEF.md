# error-gate-harness

Adversarial checks for production error policy:

1. Secret substrings must not appear in sanitized Display.
2. Retry loops must stop at budget (no unbounded retry).
3. Wrapped errors must preserve a source/cause chain.
