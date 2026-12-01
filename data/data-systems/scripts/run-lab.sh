#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

declare -A PKG=(
  [00]="m00_data_intensive_mindset"
  [01]="m01_async_messaging"
  [02]="m02_queues_semantics"
  [03]="m03_pubsub_topics"
  [04]="m04_backpressure_flow_control"
  [05]="m05_caching_strategies"
  [06]="m06_cache_consistency"
  [07]="m07_indexing_search_basics"
  [08]="m08_vector_db_sketch"
  [09]="m09_ann_hnsw_sketch"
  [10]="m10_batch_vs_stream"
  [11]="m11_replication_ha"
  [12]="m12_partitioning_sharding"
  [13]="m13_transactions_sagas"
  [14]="m14_observability_slos"
  [15]="m15_xp_testing_load_sketch"
  [16]="m16_production_failures"
  [17]="m17_delivery_ops"
  [18]="m18_raft_consensus_sketch"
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
