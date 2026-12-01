# safe-tempfile

Build a helper that creates a temp file with `O_CLOEXEC`, restrictive umask, and no symlink follow (`O_NOFOLLOW` where available). Host-testable; no setuid kits.
