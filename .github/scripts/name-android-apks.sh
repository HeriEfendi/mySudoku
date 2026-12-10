#!/usr/bin/env bash
set -euo pipefail

apk_root="${1:?Usage: name-android-apks.sh APK_ROOT OUTPUT_DIR VERSION}"
output_dir="${2:?Usage: name-android-apks.sh APK_ROOT OUTPUT_DIR VERSION}"
version="${3:?Usage: name-android-apks.sh APK_ROOT OUTPUT_DIR VERSION}"
shopt -s globstar nullglob
apks=("$apk_root"/**/*.apk)
(( ${#apks[@]} > 0 )) || { echo "No split APKs found under $apk_root" >&2; exit 1; }
mkdir -p "$output_dir"

declare -A found=()
for apk in "${apks[@]}"; do
  identifier="${apk,,}"
  case "$identifier" in
    *arm64-v8a*|*aarch64*|*arm64*) abi='arm64-v8a' ;;
    *armeabi-v7a*|*armv7*|*/arm/*|*app-arm-*|*arm-release*) abi='armeabi-v7a' ;;
    *x86_64*) abi='x86_64' ;;
    *x86*) abi='x86' ;;
    *)
      echo "Cannot determine ABI from split APK path: $apk" >&2
      printf 'Discovered APK files:\n' >&2
      printf '  %s\n' "${apks[@]}" >&2
      exit 1
      ;;
  esac

  destination="$output_dir/my-sudoku-${version}-android-${abi}.apk"
  [[ ! -e "$destination" ]] || { echo "Duplicate APK for ABI $abi" >&2; exit 1; }
  cp "$apk" "$destination"
  found["$abi"]=1
done

for abi in arm64-v8a armeabi-v7a x86_64 x86; do
  [[ -n "${found[$abi]:-}" ]] || { echo "Missing split APK for ABI $abi" >&2; exit 1; }
done
