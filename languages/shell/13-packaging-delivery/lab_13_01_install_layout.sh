#!/usr/bin/env bash
# Lab 13-01 — install layout
# WHY: Prefix layout makes packages relocatable.
# WORKED EXAMPLE: install_layout

install_layout() {
  local prefix="$1"
  mkdir -p "$prefix/bin" "$prefix/lib" "$prefix/share/man"
  printf '#!/bin/sh\necho ok\n' >"$prefix/bin/tool"
  chmod +x "$prefix/bin/tool"
}

layout_ok() {
  local prefix="$1"
  [[ -x "$prefix/bin/tool" && -d "$prefix/lib" && -d "$prefix/share/man" ]]
}
