# Runtime debugging (MasterCoder)

Attach / dumps / Valgrind / stacktraces — host façades.

| Module | Focus |
|--------|--------|
| [`00-runtime-debug-mindset/`](./00-runtime-debug-mindset/) | Runtime debug mindset |
| [`01-ptrace-attach-sm/`](./01-ptrace-attach-sm/) | ptrace attach state machine |
| [`02-wait-stop-signals/`](./02-wait-stop-signals/) | waitpid stop/signal decode |
| [`03-register-snapshot/`](./03-register-snapshot/) | Register snapshot IR |
| [`04-stack-unwind-frames/`](./04-stack-unwind-frames/) | Stack unwind frames |
| [`05-symbolicate-maps/`](./05-symbolicate-maps/) | Symbolicate via maps |
| [`06-core-dump-notes/`](./06-core-dump-notes/) | Core dump notes IR |
| [`07-minidump-streams/`](./07-minidump-streams/) | Minidump stream catalog |
| [`08-valgrind-memcheck/`](./08-valgrind-memcheck/) | Valgrind memcheck errors |
| [`09-valgrind-leaks/`](./09-valgrind-leaks/) | Valgrind leak records |
| [`10-asan-tsan-reports/`](./10-asan-tsan-reports/) | ASan/TSan report parse |
| [`11-strace-attach-filter/`](./11-strace-attach-filter/) | strace attach filter |
| [`12-dump-redaction/`](./12-dump-redaction/) | Dump redaction gates |
| [`13-delivery-runtime-debug-gate/`](./13-delivery-runtime-debug-gate/) | Delivery gate |
