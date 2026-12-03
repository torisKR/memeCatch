#!/usr/bin/env bash
# Check the rendered search page of the release without submitting an AI query.
set -euo pipefail

report() {
  local message="$1"
  printf '%s\n' "$message"
  if [[ -n "${GITHUB_STEP_SUMMARY:-}" ]]; then
    printf '### Public AI search\n\n%s\n' "$message" >>"$GITHUB_STEP_SUMMARY"
  fi
}

response_dir="$(mktemp -d)"
trap 'rm -rf -- "$response_dir"' EXIT

if ! curl --fail --silent --show-error --proto '=https' --max-time 15 --retry 1 \
  --header 'Cache-Control: no-cache' --get --data-urlencode 'q=중꺾마' \
  --dump-header "$response_dir/headers" --output "$response_dir/body" \
  https://catchmeme.com/search; then
  report 'Could not check the public search page.'
  exit 0
fi

release="$(awk -F ':[[:space:]]*' 'tolower($1) == "x-memecatch-release-sha" { sub(/\r$/, "", $2); value = $2 } END { print value }' "$response_dir/headers")"
if [[ ! "$release" =~ ^[0-9a-f]{40}$ || "$release" != "${GITHUB_SHA:-}" ]]; then
  report 'Could not verify the public search page for this release.'
elif grep -Eq '<section[^>]*[[:space:]]data-search-ai([[:space:]>]|="")' "$response_dir/body"; then
  report 'The AI search button is available on the public search page.'
else
  report 'AI search is inactive. Check MEME_AI_SEARCH_ENABLED and the OpenAI key in the VM runtime environment.'
fi
