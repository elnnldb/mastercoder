#!/usr/bin/env bash
# Lab 05-02 — redirects & heredocs
# WHY: Heredocs and redirects build self-contained scripts.
# WORKED EXAMPLE: write_heredoc; capture_stderr

write_heredoc() {
  local path="$1"
  cat >"$path" <<'EOF'
line1
line2
EOF
}

capture_stderr() {
  # run command, return stderr only
  local out
  out="$("$@" 2>&1 >/dev/null)" || true
  printf '%s\n' "$out"
}

append_line() {
  local path="$1" line="$2"
  printf '%s\n' "$line" >>"$path"
}
