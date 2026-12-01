#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

declare -A PKG=(
  [00]="m00_codegen_mindset"
  [01]="m01_schema_ast"
  [02]="m02_type_mapping"
  [03]="m03_encoding_aware_ir"
  [04]="m04_rust_emit"
  [05]="m05_java_emit"
  [06]="m06_multi_target_backend"
  [07]="m07_name_mangling_packages"
  [08]="m08_optional_presence"
  [09]="m09_constraint_codegen"
  [10]="m10_golden_roundtrip"
  [11]="m11_versioning_compat"
  [12]="m12_tooling_cli"
  [13]="m13_testing_oracle"
  [14]="m14_security_codegen"
  [15]="m15_delivery_sdk_packaging"
)

if [[ "${1:-}" == "--list" ]]; then
  for k in $(printf '%s\n' "${!PKG[@]}" | sort); do echo "$k"; done
  exit 0
fi

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 XX | XX-YY | --list" >&2
  exit 1
fi

ID="$1"
if [[ "$ID" =~ ^[0-9]{2}$ ]]; then
  cargo test -p "${PKG[$ID]}" --lib
elif [[ "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  mod="${ID%%-*}"
  num="${ID##*-}"
  cargo test -p "${PKG[$mod]}" --lib "lab_${mod}_${num}"
else
  cargo test "$@"
fi
