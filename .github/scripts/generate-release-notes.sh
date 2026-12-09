#!/usr/bin/env bash
set -euo pipefail

tag="${1:?Usage: generate-release-notes.sh TAG OUTPUT_FILE}"
output="${2:?Usage: generate-release-notes.sh TAG OUTPUT_FILE}"
repo_url="${GITHUB_SERVER_URL:-https://github.com}/${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is required}"

previous_tag="$(git describe --tags --abbrev=0 "${tag}^" 2>/dev/null || true)"
if [[ -n "$previous_tag" ]]; then
  range="${previous_tag}..${tag}"
  heading="Perubahan sejak ${previous_tag}"
else
  range="$tag"
  heading="Perubahan pada ${tag}"
fi

{
  printf '# mySudoku %s\n\n' "$tag"
  printf '## %s\n\n' "$heading"

  count=0
  while IFS=$'\t' read -r hash subject; do
    [[ -n "$hash" ]] || continue
    printf -- '- %s ([%s](%s/commit/%s))\n' "$subject" "$hash" "$repo_url" "$hash"
    count=$((count + 1))
  done < <(git log --no-merges --format='%h%x09%s' "$range")

  if (( count == 0 )); then
    printf -- '- Tidak ada commit baru sejak rilis sebelumnya.\n'
  fi

  printf '\n[Bandingkan perubahan lengkap](%s/compare/%s...%s)\n' "$repo_url" "${previous_tag:-$(git rev-list --max-parents=0 "$tag" | tail -n1)}" "$tag"
} > "$output"
