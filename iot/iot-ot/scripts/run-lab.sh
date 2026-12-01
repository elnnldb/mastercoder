#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

declare -A PKG=(
  [00]="m00_iot_vs_ot_mindset"
  [01]="m01_device_identity_provisioning"
  [02]="m02_mqtt_telemetry"
  [03]="m03_edge_gateway_sketch"
  [04]="m04_time_series_buffers"
  [05]="m05_ota_device_update_sketch"
  [06]="m06_ot_plc_scan_cycle_sketch"
  [07]="m07_ot_modbus_sketch"
  [08]="m08_ot_opcua_mental_model"
  [09]="m09_safety_interlocks"
  [10]="m10_airgap_zones_purdue"
  [11]="m11_protocols_security"
  [12]="m12_anomaly_basics"
  [13]="m13_architecture_digital_twin_sketch"
  [14]="m14_xp_testing_hardware_in_loop_fake"
  [15]="m15_production_issues"
  [16]="m16_compliance_logging"
  [17]="m17_delivery_fleet"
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
