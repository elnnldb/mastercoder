#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

declare -A PKG=(
  [00]="m00_streaming_mindset"
  [01]="m01_framing_length_prefix"
  [02]="m02_json_tokenizer"
  [03]="m03_json_dom_vs_sax"
  [04]="m04_protobuf_wire_types"
  [05]="m05_protobuf_decode_sketch"
  [06]="m06_asn1_ber_tlv"
  [07]="m07_asn1_der_strict"
  [08]="m08_csv_edge_cases"
  [09]="m09_schema_evolution"
  [10]="m10_zero_copy_views"
  [11]="m11_backpressure_parsers"
  [12]="m12_fuzz_reject_garbage"
  [13]="m13_xp_golden_vectors"
  [14]="m14_production_partial_messages"
  [15]="m15_security_parser_dos"
  [16]="m16_delivery_schema_registry_sketch"
  [17]="m17_asn1_encoding_rules_map"
  [18]="m18_asn1_cer_canonical"
  [19]="m19_asn1_oer_coer"
  [20]="m20_asn1_per_aligned"
  [21]="m21_cbor_minimal"
  [22]="m22_avro_schema_sketch"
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
  cargo test -p "${PKG[$ID]}"
elif [[ "$ID" =~ ^[0-9]{2}-[0-9]{2}$ ]]; then
  mod="${ID%%-*}"
  num="${ID##*-}"
  cargo test -p "${PKG[$mod]}" "lab_${mod}_${num}"
else
  cargo test "$@"
fi
