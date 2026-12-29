#!/usr/bin/env bash
# Runs an exact, non-empty set of ignored tests: a missing or added selection
# fails before anything runs, so an interop case cannot silently stop running.
set -euo pipefail

usage() {
    echo "usage: $0 [-p <pkg>] [--features <list>] [--lib | --test <name>] <test> [<test>...]" >&2
    exit 2
}

pkg=honk-outbound
features=''
target=()
while [[ ${1:-} == -p || ${1:-} == --features || ${1:-} == --lib || ${1:-} == --test ]]; do
    case $1 in
        -p) [[ $# -ge 2 ]] || usage; pkg="$2"; shift 2 ;;
        --features) [[ $# -ge 2 ]] || usage; features="$2"; shift 2 ;;
        --lib) target+=(--lib); shift ;;
        --test) [[ $# -ge 2 ]] || usage; target+=(--test "$2"); shift 2 ;;
    esac
done
[[ $# -ge 1 && ${#target[@]} -gt 0 ]] || usage

filter=''
for test in "$@"; do
    if [[ -n $filter ]]; then
        filter+=' or '
    fi
    filter+="test(=$test)"
done

feature_args=()
if [[ -n $features ]]; then
    feature_args=(--features "$features")
fi

run=(cargo nextest run -p "$pkg" "${feature_args[@]}" "${target[@]}" --profile ci
    --run-ignored only -E "$filter" --no-tests fail)

echo "==> ${run[*]}"
list=$(cargo nextest list -p "$pkg" "${feature_args[@]}" "${target[@]}" --profile ci \
    --run-ignored only -E "$filter" --message-format json)
jq -e --args '
    [."rust-suites"[].testcases | to_entries[]
      | select(.value["filter-match"].status == "matches" and .value.ignored) | .key]
    | sort == ($ARGS.positional | sort)
' <<<"$list" "$@" || {
    echo "selection does not match the requested ignored tests exactly" >&2
    exit 1
}

"${run[@]}"
