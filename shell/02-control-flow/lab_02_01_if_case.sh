#!/usr/bin/env bash
# Lab 02-01 — if & case
# WHY: case is the dispatch tool for CLIs.
# WORKED EXAMPLE: http_class; role_for

http_class() {
  local code="$1"
  case "$code" in
    1??) echo informational ;;
    2??) echo success ;;
    3??) echo redirect ;;
    4??) echo client ;;
    5??) echo server ;;
    *) echo unknown ;;
  esac
}

role_for() {
  local user="$1"
  if [[ "$user" == admin ]]; then echo wheel
  elif [[ "$user" == deploy ]]; then echo ship
  else echo user
  fi
}
