#!/usr/bin/env bash
# Which qualification a change needs (SPEC.md §9.4, the documentation route,
# #598), decided from two exact Git trees and nothing else: no path filter,
# pull request text, label, branch name or author decides it.
#
#   ci-impact.sh classify BASELINE CANDIDATE
#       prints `docs` when the tree of CANDIDATE differs from the tree of
#       BASELINE only in documentation paths of the inventory BASELINE
#       commits, each modified in place as a regular file of mode 100644, or
#       in Markdown files under docs/ added or deleted under the controls
#       below, and otherwise prints `full` and the first reason,
#       tab-separated. It exits 0 either way; any other exit, or any other
#       output, is no decision, and a caller treats it as `full`.
#
#   ci-impact.sh classify-as BASELINE CANDIDATE
#       the same verdict, by the classifier as BASELINE commits it (none is
#       `full`): what every caller uses, so a change to this file never
#       decides its own route.
#
#   ci-impact.sh admit ci|repro BASELINE CANDIDATE
#   ci-impact.sh admit-as ci|repro BASELINE CANDIDATE
#       `docs` only when the runs of `ci.yml` (or `reproducibility.yml`)
#       qualified the tree of BASELINE in full and `classify` says `docs`;
#       `admit-as` runs the copy BASELINE commits, so that both the reading
#       of the evidence and the classification are the code of a qualified
#       commit. The plan, the final qualification and the reproducibility
#       route each require it.
#
#   ci-impact.sh repro-route
#       what the `repro` job of `reproducibility.yml` runs (below), written
#       to GITHUB_OUTPUT as `route` (`full` or `docs`) and `baseline`.
#
# Which paths, and why. The inventory `.github/documentation-inventory.tsv`
# names every tracked path that looks like documentation, an asset, a license
# or a site configuration, with its class. The classifier reads the copy
# BASELINE commits, so the inventory of a qualified commit decides, and a
# candidate's change to it never decides its own route. Three classes are
# documentation, each confined here to the one shape of path its audit
# covered, whatever a row says (`documentation_class`); every reader of each
# was audited and runs on the documentation route (§9.4, VERIFICATION.md), in
# honesty or the `documentation` job:
#   readme  README.md      validate-model (audit-deferral, the R2 vocabulary
#                          of the meta-gate, audit-documentation,
#                          audit-source-authority), RP-11 (its capability
#                          claims), RP-12 (the crate package ships it as
#                          `readme`)
#   guide   docs/**/*.md   validate-model (audit-documentation, which reads
#                          every Markdown file Git tracks under docs/,
#                          audit-deferral, audit-source-authority), RP-03
#   logo    the two logos  audit-documentation (README.md's image, and each
#                          logo's type), RP-03
# No writer reads them, and no example, golden file, oracle, export package
# or Lean module is built from them, so their bytes reach no artifact the
# full gate compares; `check_documentation_inventory.py` refuses a manifest
# or an `include_str!` that would read one. SPEC.md, AGENTS.md, CHANGELOG.md,
# VERIFICATION.md, CONFORMANCE.md and ERRORS.md are not documentation: they
# are written, normative, carry pinned authority, or are read by the
# release; nor are the Markdown files of bootstrap/, examples/, tests/ or
# model/, which cases and fixtures read. Every class but the three, a path
# the inventory does not name, and an inventory that cannot be read are
# `full`. A path moves to a documentation class only with the same audit,
# recorded in VERIFICATION.md, by a change the full gate qualifies: neither
# this file nor the inventory is a documentation path.
#
# Renames are not detected (`--no-renames`): a renamed file is the deletion
# of one path and the addition of another. A mode change, a symbolic link, a
# submodule, a type change and an identical tree are each `full`. An added
# path is documentation only when it is a regular file of mode 100644, a
# Markdown file under docs/ whose every component is a plain ASCII name
# (letters, digits, `.`, `_` and `-`, never first `.` or `-`), that no other
# path of the candidate equals but for case, and that the candidate's
# inventory adds as a `guide` row. A deleted path is documentation only when
# the baseline's inventory classes it `guide`, no file of the candidate
# names its file name (so nothing is left pointing at it), and the
# candidate's inventory drops its row. The candidate's inventory may differ
# from the baseline's by those rows and nothing else.
set -euo pipefail

inventory_path=.github/documentation-inventory.tsv
# The classes of the inventory; a row of any other is a malformed inventory.
inventory_classes=' readme guide logo banner generated contract release license ci authority compiled fixture '
rows_file=${LEXLEAN_CI_ROWS:-.github/vv-rows.json}
repo=${REPO:-}

# Read-only GitHub evidence lookup, as `.github/scripts/ci-provider-read.sh`
# makes it (#603): a partial paginated response from a failed request is never
# evidence, so the whole identical read is retried, then refused. Defined here
# rather than sourced, because the caller runs this file as the copy a
# baseline commits, from a temporary path with no sibling scripts.
ci_provider_read() {
  local output attempt status=1
  for attempt in 1 2 3; do
    if output=$(timeout 30s gh api "$@"); then
      printf '%s\n' "$output"
      return 0
    else
      status=$?
    fi
    printf 'CI evidence read failed (attempt %s/3, exit %s)\n' "$attempt" "$status" >&2
    if [ "$attempt" -lt 3 ]; then
      sleep "$((attempt * 2))"
    fi
  done
  return "$status"
}

ci_reuse_note() { printf 'CI reuse: %s\n' "$*" >&2; }

# Whether PATH, of inventory class CLASS, is documentation: the class is one
# of the three, and the path has the one shape that class's audit covered,
# so a row that puts a path in the wrong class changes nothing.
documentation_class() {
  case "$1" in
    readme) [ "$2" = README.md ] ;;
    # Git names no path with a `.` or `..` component, so a prefix is a tree.
    guide)
      # Architecture records are policy, not descriptive guides; case aliases
      # cannot turn a policy record into a documentation-only change.
      case "${2,,}" in docs/readme.md|docs/adr|docs/adr/*|docs/architecture|docs/architecture/*) return 1 ;; esac
      case "$2" in docs/*.md) return 0 ;; esac; return 1 ;;
    logo) [ "$2" = assets/lexlean-logo.png ] || [ "$2" = assets/lexlean-logo.svg ] ;;
    *) return 1 ;;
  esac
}

# Whether PATH is a plain name: `/`-separated components of ASCII letters,
# digits, `.`, `_` and `-`, none first `.` or `-` (so no hidden file, no
# option, no space, newline, quote or other script), at most 200 bytes.
plain_path() {
  local LC_ALL=C
  [ "${#1}" -le 200 ] && [[ "$1" =~ ^[A-Za-z0-9_][A-Za-z0-9._-]*(/[A-Za-z0-9_][A-Za-z0-9._-]*)*$ ]] \
    && portable_path "$1"
}

# Whether every component of PATH can be checked out on Windows, a supported
# host the documentation route does not run: no component ends in `.` (Windows
# drops it, so `dir.` and `dir` collide), and no component's stem, the part
# before its first `.`, is a reserved device name in any case (`CON.md` and
# `aux.notes.md` name the device). PATH is already plain ASCII, so the
# reserved characters and trailing spaces cannot occur.
portable_path() {
  local LC_ALL=C part stem
  local -a parts
  IFS=/ read -r -a parts <<< "$1"
  for part in "${parts[@]}"; do
    [[ "$part" != *. ]] || return 1
    stem=${part%%.*}
    stem=${stem^^}
    [[ ! "$stem" =~ ^(CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9])$ ]] || return 1
  done
}

# Whether PATH may be a row of the inventory: a plain name, but that a
# component may begin with `.` (`.github/`); Git names no `.` or `..`.
inventory_row_path() {
  local LC_ALL=C
  [ "${#1}" -le 200 ] && [[ "$1" =~ ^[A-Za-z0-9_.][A-Za-z0-9._-]*(/[A-Za-z0-9_.][A-Za-z0-9._-]*)*$ ]]
}

# Whether PATH is a name an added guide may have: a plain name under docs/
# whose last component ends in `.md`.
plain_guide_path() {
  plain_path "$1" && documentation_class guide "$1"
}

# The rows of the inventory TREE commits into `inventory_class` (path to
# class); fails on no inventory, a row that is not `class<TAB>path<TAB>readers`
# with each field present, an unknown class, a path that is no row path, a
# path twice, and an inventory with no row.
declare -A inventory_class=()
load_inventory() {
  local tree=$1 text line class path readers rest tabs
  inventory_class=()
  text=$(git cat-file blob "$tree:$inventory_path" 2>/dev/null) || return 1
  while IFS= read -r line; do
    case "$line" in '' | '#'*) continue ;; esac
    tabs=${line//[^$'\t']/}
    [ "${#tabs}" -eq 2 ] || return 1
    IFS=$'\t' read -r class path readers rest <<< "$line"
    [ -n "$class" ] && [ -n "$path" ] && [ -n "$readers" ] && [ -z "$rest" ] || return 1
    case "$inventory_classes" in *" $class "*) ;; *) return 1 ;; esac
    inventory_row_path "$path" || return 1
    [ -z "${inventory_class[$path]+set}" ] || return 1
    inventory_class[$path]=$class
  done <<< "$text"
  [ "${#inventory_class[@]}" -gt 0 ]
}

# The inventory TREE commits, but the rows of the paths named by DROP (plain
# paths, one per line).
inventory_without() {
  git cat-file blob "$1:$inventory_path" | awk -F'\t' -v drop="$2" '
    BEGIN { n = split(drop, list, "\n"); for (i = 1; i <= n; i++) if (list[i] != "") gone[list[i]] = 1 }
    /^#/ || !($2 in gone) { print }'
}

# Whether the file TREES lists (NUL-separated) holds two paths under docs/,
# or two directories holding them, that differ only in case, or a path there
# that is not plain: on a file system that folds case one would replace the
# other, and nothing the gate reads would say so.
docs_case_collision() {
  local listing=$1 path prefix part key
  local -A seen=()
  local -a parts
  while IFS= read -r -d '' path; do
    case "${path,,}" in docs/*) ;; *) continue ;; esac
    plain_path "$path" || return 0
    prefix=''
    IFS=/ read -r -a parts <<< "$path"
    for part in "${parts[@]}"; do
      prefix=${prefix:+$prefix/}$part
      key=${prefix,,}
      if [ -n "${seen[$key]+set}" ] && [ "${seen[$key]}" != "$prefix" ]; then
        return 0
      fi
      seen[$key]=$prefix
    done
  done < "$listing"
  return 1
}

# The verdict for BASELINE and CANDIDATE, as described above.
classify() (
  local baseline=$1 candidate=$2 base_tree head_tree meta path old_mode new_mode status count=0
  local listing tree_listing class inventory_changed=false added='' deleted='' rows name
  base_tree=$(git rev-parse --verify --quiet "$baseline^{tree}") || {
    printf 'full\tthe baseline %s is not a commit here\n' "$baseline"
    return 0
  }
  head_tree=$(git rev-parse --verify --quiet "$candidate^{tree}") || {
    printf 'full\tthe candidate %s is not a commit here\n' "$candidate"
    return 0
  }
  if [ "$base_tree" = "$head_tree" ]; then
    printf 'full\tthe trees are identical: there is no documentation change to route\n'
    return 0
  fi
  # The baseline's inventory decides which paths are documentation.
  if ! load_inventory "$base_tree"; then
    printf 'full\tthe baseline %s carries no readable documentation inventory (%s)\n' "$baseline" "$inventory_path"
    return 0
  fi
  # `-z` keeps every byte of a path, so a name with a newline, a tab or a
  # quote is compared as it is and never as Git would quote it.
  # Capture the complete NUL-delimited listing before making a decision.
  # Process substitution hides git's exit status, so a partial listing
  # followed by a failure could otherwise admit a mixed change.
  listing=$(mktemp) && tree_listing=$(mktemp) || {
    printf 'full\tthe difference of the two trees could not be listed\n'
    return 0
  }
  trap 'rm -f -- "$listing" "$tree_listing"' EXIT
  if ! git diff-tree -r -z --no-renames --raw "$base_tree" "$head_tree" > "$listing"; then
    printf 'full\tthe difference of the two trees could not be listed\n'
    return 0
  fi
  while IFS= read -r -d '' meta; do
    if ! IFS= read -r -d '' path; then
      printf 'full\tthe difference of the two trees is incomplete\n'
      return 0
    fi
    count=$((count + 1))
    # `:<old mode> <new mode> <old blob> <new blob> <status>`
    read -r old_mode new_mode _ _ status <<< "${meta#:}"
    case "$status" in
      M)
        if [ "$old_mode" != 100644 ] || [ "$new_mode" != 100644 ]; then
          printf 'full\t%q is not a regular file of mode 100644 on both sides (%s to %s)\n' \
            "$path" "$old_mode" "$new_mode"
          return 0
        fi
        if [ "$path" = "$inventory_path" ]; then
          inventory_changed=true
          continue
        fi
        class=${inventory_class[$path]:-}
        if ! documentation_class "$class" "$path"; then
          if [ -n "$class" ]; then
            printf 'full\t%q is not a documentation path (the inventory classes it `%s`)\n' "$path" "$class"
          else
            printf 'full\t%q is not a documentation path (the inventory does not name it)\n' "$path"
          fi
          return 0
        fi
        ;;
      A)
        if [ "$new_mode" != 100644 ] || ! plain_guide_path "$path"; then
          printf 'full\t%q is not modified in place (status A): an added path is documentation only as a regular file of mode 100644 named as a Markdown file under docs/ with a plain name\n' "$path"
          return 0
        fi
        added+="$path"$'\n'
        ;;
      D)
        class=${inventory_class[$path]:-}
        if [ "$old_mode" != 100644 ] || [ "$class" != guide ] || ! documentation_class guide "$path"; then
          printf 'full\t%q is not modified in place (status D): a deleted path is documentation only as a `guide` of the inventory\n' "$path"
          return 0
        fi
        deleted+="$path"$'\n'
        ;;
      *)
        printf 'full\t%q is not modified in place (status %s)\n' "$path" "$status"
        return 0
        ;;
    esac
  done < "$listing"
  # A truncated record or an empty listing of different trees decides nothing.
  if [ -n "$meta" ]; then
    printf 'full\tthe difference of the two trees is incomplete\n'
    return 0
  fi
  if [ "$count" -eq 0 ]; then
    printf 'full\tthe difference of the two trees could not be listed\n'
    return 0
  fi
  if [ -z "$added$deleted" ]; then
    if [ "$inventory_changed" = true ]; then
      printf 'full\t%s changed, and no documentation path was added or deleted\n' "$inventory_path"
      return 0
    fi
    printf 'docs\n'
    return 0
  fi
  # A path added or deleted: the candidate's inventory records exactly that,
  # and nothing else of it moved.
  if [ "$inventory_changed" != true ]; then
    printf 'full\t%s does not record the documentation paths added or deleted\n' "$inventory_path"
    return 0
  fi
  local base_rest head_rest
  base_rest=$(inventory_without "$base_tree" "$deleted") && head_rest=$(inventory_without "$head_tree" "$added") || {
    printf 'full\tthe inventories could not be read\n'
    return 0
  }
  if [ "$base_rest" != "$head_rest" ]; then
    printf 'full\t%s differs from the baseline'"'"'s in more than the rows of the guides added or deleted\n' "$inventory_path"
    return 0
  fi
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    rows=$(git cat-file blob "$head_tree:$inventory_path" | awk -F'\t' -v p="$path" '!/^#/ && $2 == p') || rows=''
    if [ "$(printf '%s\n' "$rows" | grep -c .)" -ne 1 ] \
      || ! printf '%s\n' "$rows" | grep -qxE "guide"$'\t'"[^"$'\t'"]+"$'\t'"[^"$'\t'"]+"; then
      printf 'full\t%q is added without exactly one `guide` row of %s that names its readers\n' "$path" "$inventory_path"
      return 0
    fi
  done <<< "$added"
  if [ -n "$added" ]; then
    if ! git ls-tree -r -z --name-only "$head_tree" > "$tree_listing" || docs_case_collision "$tree_listing"; then
      printf 'full\ttwo paths under docs/ of the candidate differ only in case, or could not be listed\n'
      return 0
    fi
  fi
  # Nothing of the candidate may still name a deleted guide by its file name:
  # a link, a manifest, a script or prose left pointing at nothing.
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    name=${path##*/}
    if git grep -q -F -e "$name" "$head_tree" --; then
      printf 'full\t%q is deleted, and a file of the candidate still names %s\n' "$path" "$name"
      return 0
    elif [ "$?" -ne 1 ]; then
      printf 'full\tthe candidate could not be searched for %q\n' "$name"
      return 0
    fi
  done <<< "$deleted"
  printf 'docs\n'
)

# The verdict of the classifier as BASELINE commits it, on BASELINE and
# CANDIDATE: a baseline without this file is `full`, so the route starts only
# once a qualified commit carries the classifier.
classify_as() {
  local baseline=$1 candidate=$2 script verdict
  script=$(mktemp)
  if ! git cat-file blob "$baseline:.github/ci-impact.sh" > "$script" 2>/dev/null; then
    rm -f "$script"
    printf 'full\tthe baseline %s carries no classifier\n' "$baseline"
    return 0
  fi
  verdict=$(bash "$script" classify "$baseline" "$candidate") || verdict="full"$'\t'"the classifier of $baseline failed"
  rm -f "$script"
  printf '%s\n' "$verdict"
}

# These are the four auxiliary §8.3 contexts, not the number of matrix rows.
# Linux x86-64 is the normative gate; Intel macOS is a static aggregate. Every
# required context must occur exactly once, so a duplicate or foreign context
# cannot replace a missing host even when the total count remains four.
hosts_passed() {
  awk -F'\t' '
    BEGIN {
      expected["build and non-Lean tests (aarch64-unknown-linux-gnu)"] = 1
      expected["build and non-Lean tests (x86_64-apple-darwin)"] = 1
      expected["build and non-Lean tests (aarch64-apple-darwin)"] = 1
      expected["build and non-Lean tests (x86_64-pc-windows-msvc)"] = 1
    }
    /^build and non-Lean tests \(/ {
      if (!($1 in expected) || ++seen[$1] != 1 || $2 != "success") bad = 1
    }
    END {
      for (host in expected) if (seen[host] != 1) bad = 1
      exit bad
    }'
}

# Whether a jobs listing (`name<TAB>conclusion`) is the whole gate without its
# Intel macOS jobs, passed: every job concluded `success` but those Intel jobs,
# which were skipped, and the run holds the Intel context exactly once and
# skipped, the join of Atlas, the three other supported-host contexts exactly
# once, and every leg of the rows file.
linux_passed() {
  local names=$1 part parts job
  printf '%s\n' "$names" | awk -F'\t' '
    $1 == "build and non-Lean tests (x86_64-apple-darwin)" { intel++ }
    $1 == "Intel test construction and local targets" || $1 ~ /^Intel conformance \(/ \
      || $1 == "build and non-Lean tests (x86_64-apple-darwin)" {
      if ($2 != "skipped") bad = 1
      next
    }
    $2 != "success" { bad = 1 }
    END { exit bad || intel != 1 }' || return 1
  printf '%s\n' "$names" | grep -xF $'atlas (join)\tsuccess' >/dev/null || return 1
  printf '%s\n' "$names" | awk -F'\t' '
    BEGIN {
      expected["build and non-Lean tests (aarch64-unknown-linux-gnu)"] = 1
      expected["build and non-Lean tests (aarch64-apple-darwin)"] = 1
      expected["build and non-Lean tests (x86_64-pc-windows-msvc)"] = 1
    }
    /^build and non-Lean tests \(/ {
      if ($1 == "build and non-Lean tests (x86_64-apple-darwin)") next
      if (!($1 in expected) || ++seen[$1] != 1 || $2 != "success") bad = 1
    }
    END {
      for (host in expected) if (seen[host] != 1) bad = 1
      exit bad
    }' || return 1
  # The legs every run must hold. A failed or empty read would make the loop
  # below check nothing and accept any run, so it is no verified run (#603).
  parts=$(jq -r '.[].part' "$rows_file") && [ -n "$parts" ] || return 1
  for part in $parts; do
    job="just vv ($part)"
    [ "$part" != honesty ] || job=honesty
    printf '%s\n' "$names" | grep -xF "$job"$'\tsuccess' >/dev/null || return 1
  done
}

# The id of a pull request run, or a dispatched run, of this workflow on
# COMMIT that ran every job of the gate and passed every one. A draft run has
# honesty and the `rest` leg, so it is never one: the run must hold the join of
# Atlas, every exact supported-host context, and every leg of the rows file,
# and no job that did not conclude `success`. With MODE `linux`, a run that
# passed every job but the Intel macOS jobs it skipped counts as well, and the
# run's ID is followed by `linux` or `whole`, which says which it was: the
# provider is read once, so a read that failed is never retried by a second
# search and taken for a verified run (#633).
#
# With EVENTS `any`, a push run counts too: the qualified baseline of the
# documentation route may be a commit of the line whose own push run was the
# whole gate.
full_run_of() {
  local commit=$1 mode=${2:-whole} events=${3:-pull} runs id names filter parts part job
  filter="select(.event == \"pull_request\" or .event == \"workflow_dispatch\")"
  [ "$events" != any ] || filter="select(.event == \"pull_request\" or .event == \"workflow_dispatch\" or .event == \"push\")"
  # The legs every run must hold. A failed or empty read would make the
  # checks below check nothing and accept any run, so it is no verified run
  # (#603).
  parts=$(jq -r '.[].part' "$rows_file") && [ -n "$parts" ] || { ci_reuse_note "$commit: invalid or empty expected rows"; return 1; }
  runs=$(completed_runs ci.yml "$commit" "$filter") || { ci_reuse_note "$commit: successful run lookup failed"; return 1; }
  [ -n "$runs" ] || { ci_reuse_note "$commit: no eligible successful run returned"; return 1; }
  for id in $runs; do
    names=$(run_jobs "$id") || { ci_reuse_note "run $id: job lookup failed"; continue; }
    if [ "$mode" = linux ] && linux_passed "$names"; then
      ci_reuse_note "run $id: gate accepted for $commit with its Intel macOS jobs skipped"
      printf '%s linux\n' "$id"
      return 0
    fi
    if ! printf '%s\n' "$names" | awk -F'\t' '$2 != "success" { bad = 1 } END { exit bad }'; then
      ci_reuse_note "run $id: empty or non-success job listing"
      continue
    fi
    if ! printf '%s\n' "$names" | grep -xF $'atlas (join)\tsuccess' >/dev/null; then
      ci_reuse_note "run $id: missing successful Atlas join"
      continue
    fi
    if ! printf '%s\n' "$names" | hosts_passed; then
      ci_reuse_note "run $id: required host contexts absent, duplicated, foreign or unsuccessful"
      continue
    fi
    for part in $parts; do
      job="just vv ($part)"
      [ "$part" != honesty ] || job=honesty
      if ! printf '%s\n' "$names" | grep -xF "$job"$'\tsuccess' >/dev/null; then
        ci_reuse_note "run $id: missing successful required row $part"
        continue 2
      fi
    done
    ci_reuse_note "run $id: complete gate accepted for $commit"
    if [ "$mode" = linux ]; then
      printf '%s whole\n' "$id"
    else
      printf '%s\n' "$id"
    fi
    return 0
  done
  return 1
}

# The ids of the runs of WORKFLOW of this repository on COMMIT that completed
# with `success` and that FILTER (a jq filter on the run) keeps. Read whole by
# `ci_provider_read`, every page, and checked here rather than by the query,
# so a run on another commit never stands for this one (#620).
completed_runs() {
  local workflow=$1 commit=$2 filter=$3
  ci_provider_read "repos/$repo/actions/workflows/$workflow/runs?head_sha=$commit&per_page=30" --paginate \
    --jq ".workflow_runs[] | select(.status == \"completed\" and .conclusion == \"success\") | select(.head_sha == \"$commit\") | select(.head_repository.full_name == \"$repo\") | $filter | .id"
}

# The jobs of run ID, `name<TAB>conclusion`. Pages of 50: after a failed job
# of run 45316289312 was run again, GitHub answered its 70-job listing with
# HTTP 502 at 60 or more a page every time, so retrying a page of 100 could
# never read it (#603).
run_jobs() {
  ci_provider_read "repos/$repo/actions/runs/$1/jobs?per_page=50" --paginate \
    --jq '.jobs[] | "\(.name)\t\(.conclusion)"'
}

# The steps of the `repro` job of run ID that passed, `name<TAB>conclusion`.
repro_steps() {
  ci_provider_read "repos/$repo/actions/runs/$1/jobs?per_page=50" --paginate \
    --jq '.jobs[] | select(.name == "repro" and .conclusion == "success") | .steps[] | "\(.name)\t\(.conclusion)"'
}

# Whether a jobs listing is the whole gate, passed: every job concluded
# `success`, and the run holds the join of Atlas, every exact supported-host
# context, and every leg of the rows file.
whole_passed() {
  local names=$1 parts part job
  printf '%s\n' "$names" | awk -F'\t' '$2 != "success" { bad = 1 } END { exit bad }' || return 1
  printf '%s\n' "$names" | grep -xF $'atlas (join)\tsuccess' >/dev/null || return 1
  printf '%s\n' "$names" | hosts_passed || return 1
  # The legs every run must hold. A failed or empty read would make the loop
  # below check nothing and accept any run, so it is no verified run (#603).
  parts=$(jq -r '.[].part' "$rows_file") && [ -n "$parts" ] || return 1
  for part in $parts; do
    job="just vv ($part)"
    [ "$part" != honesty ] || job=honesty
    printf '%s\n' "$names" | grep -xF "$job"$'\tsuccess' >/dev/null || return 1
  done
}

# `docs` when RUN is a passed run of this repository's `ci.yml` on a commit
# whose tree is the tree of COMMIT and its jobs are the whole gate (MODE
# `whole`), or the whole gate but its skipped Intel jobs (`linux`); otherwise
# `full` and why. The final qualification reads a run another rests on with
# it, rather than trusting the plan that named the run.
verified_run() {
  local run=$1 mode=$2 commit=$3 meta sha owner event conclusion path names
  meta=$(ci_provider_read "repos/$repo/actions/runs/$run" \
    --jq '"\(.head_sha)\t\(.head_repository.full_name)\t\(.event)\t\(.conclusion)\t\(.path)"') || {
    printf 'full\trun %s cannot be read\n' "$run"
    return 0
  }
  IFS=$'\t' read -r sha owner event conclusion path <<< "$meta"
  if [ "$owner" != "$repo" ] || [ "$conclusion" != success ] || [ "$path" != .github/workflows/ci.yml ]; then
    printf 'full\trun %s is no passed run of ci.yml of %s\n' "$run" "$repo"
    return 0
  fi
  case "$event" in pull_request | workflow_dispatch | push) ;; *)
    printf 'full\trun %s was started by %s\n' "$run" "$event"
    return 0 ;;
  esac
  git cat-file -e "$sha^{commit}" 2>/dev/null || git fetch --quiet --depth=1 origin "$sha" 2>/dev/null || true
  if [ "$(git rev-parse --verify --quiet "$sha^{tree}")" != "$(git rev-parse --verify --quiet "$commit^{tree}")" ] \
    || [ -z "$(git rev-parse --verify --quiet "$sha^{tree}")" ]; then
    printf 'full\trun %s did not verify the tree of %s\n' "$run" "$commit"
    return 0
  fi
  names=$(run_jobs "$run") || {
    printf 'full\tthe jobs of run %s cannot be read\n' "$run"
    return 0
  }
  if whole_passed "$names" || { [ "$mode" = linux ] && linux_passed "$names"; }; then
    printf 'docs\n'
    return 0
  fi
  printf 'full\trun %s did not pass the %s gate\n' "$run" "$mode"
}

# The full run (above) that verified the tree of COMMIT: one of COMMIT itself,
# or, while the commit is a merge whose tree is the tree of its second parent,
# one of that parent, at most four merges below the commit the run is for
# (DEPTH counts merges already walked), as `release-gate.sh` walks. A cut lands this way: the
# release merge lands the regenerated head's tree, and the pull request that
# carries the line to `main` lands the release merge's.
verified_tree_run() {
  local commit=$1 depth=${2:-0} mode=${3:-whole} events=${4:-pull}
  while :; do
    if full_run_of "$commit" "$mode" "$events"; then
      return 0
    fi
    [ "$depth" -lt 4 ] || { ci_reuse_note "$commit: ancestry search limit reached"; return 1; }
    # The plan's checkout is shallow; deepen it for the commit it walks.
    git rev-parse --verify --quiet "$commit^2" >/dev/null \
      || git fetch --quiet --depth=2 origin "$commit" 2>/dev/null || { ci_reuse_note "$commit: cannot deepen ancestry"; return 1; }
    git rev-parse --verify --quiet "$commit^2" >/dev/null || { ci_reuse_note "$commit: no second parent available"; return 1; }
    [ "$(git rev-parse "$commit^{tree}")" = "$(git rev-parse "$commit^2^{tree}")" ] || { ci_reuse_note "$commit: second-parent tree differs"; return 1; }
    commit=$(git rev-parse "$commit^2")
    depth=$((depth + 1))
  done
}

# The jobs of a run whose plan routed it to documentation and that passed:
# the plan, honesty, the `docs` job and the final qualification concluded
# `success`, once each, and every other job was skipped. Such a run is never
# the whole gate (it holds no leg but honesty, no Atlas join and no host).
docs_passed() {
  local names=$1 job
  for job in plan honesty 'documentation' qualification; do
    [ "$(printf '%s\n' "$names" | awk -F'\t' -v job="$job" '$1 == job' | wc -l)" -eq 1 ] || return 1
    printf '%s\n' "$names" | grep -xF "$job"$'\tsuccess' >/dev/null || return 1
  done
  printf '%s\n' "$names" | awk -F'\t' '
    $1 == "plan" || $1 == "honesty" || $1 == "documentation" || $1 == "qualification" { next }
    $2 != "skipped" { bad = 1 }
    END { exit bad }'
}

# The id of a pull request or dispatched run on COMMIT that passed the
# documentation route, as `docs_passed` reads it.
docs_run_of() {
  local commit=$1 runs id names
  runs=$(completed_runs ci.yml "$commit" 'select(.event == "pull_request" or .event == "workflow_dispatch")') || return 1
  for id in $runs; do
    names=$(run_jobs "$id") || continue
    if docs_passed "$names"; then
      printf '%s\n' "$id"
      return 0
    fi
  done
  return 1
}

# Whether a push run on COMMIT ran honesty and every Intel macOS job and
# passed them, every other job but the plan and the qualification skipped:
# the run a push makes when the pull request head of its tree passed the
# whole gate but those Intel jobs.
intel_completed() {
  local commit=$1 runs id names
  runs=$(completed_runs ci.yml "$commit" 'select(.event == "push")') || return 1
  for id in $runs; do
    names=$(run_jobs "$id") || continue
    printf '%s\n' "$names" | grep -xF $'honesty\tsuccess' >/dev/null || continue
    printf '%s\n' "$names" | grep -xF $'Intel test construction and local targets\tsuccess' >/dev/null || continue
    printf '%s\n' "$names" | grep -xF $'build and non-Lean tests (x86_64-apple-darwin)\tsuccess' >/dev/null || continue
    printf '%s\n' "$names" | awk -F'\t' '
      $1 ~ /^Intel conformance \(/ { lanes++; if ($2 != "success") bad = 1; next }
      $1 == "plan" || $1 == "honesty" || $1 == "qualification" \
        || $1 == "Intel test construction and local targets" \
        || $1 == "build and non-Lean tests (x86_64-apple-darwin)" { if ($2 != "success") bad = 1; next }
      $2 != "skipped" { bad = 1 }
      END { exit bad || lanes < 1 }' || continue
    printf '%s\n' "$id"
    return 0
  done
  return 1
}

# Whether the tree of COMMIT was qualified in full by runs of this workflow:
# a run that was the whole gate passed on it (by the walk down equal-tree
# merges, any event), or COMMIT is a merge whose tree is its second parent's,
# the whole gate but the Intel jobs passed on that parent, and the push run
# of COMMIT completed those Intel jobs.
qualified_tree() {
  local commit=$1
  verified_tree_run "$commit" 0 whole any && return 0
  intel_completed "$commit" >/dev/null || return 1
  git rev-parse --verify --quiet "$commit^2" >/dev/null \
    || git fetch --quiet --depth=2 origin "$commit" 2>/dev/null || return 1
  git rev-parse --verify --quiet "$commit^2" >/dev/null || return 1
  [ "$(git rev-parse "$commit^{tree}")" = "$(git rev-parse "$commit^2^{tree}")" ] || return 1
  verified_tree_run "$(git rev-parse "$commit^2")" 1 linux
}

# Recheck governance scope using the exact baseline's verifier and its full
# qualification evidence. Missing code, non-ancestry or any error refuses.
governance_admit() (
  local baseline=$1 candidate=$2 mode=${3:-ci} trusted file
  [[ "$baseline" =~ ^[0-9a-f]{40}$ ]] || return 1
  candidate=$(git rev-parse --verify "$candidate^{commit}") || return 1
  git merge-base --is-ancestor "$baseline" "$candidate" || return 1
  qualified_tree "$baseline" >/dev/null || return 1
  case "$mode" in
    ci) ;;
    repro) repro_verified "$baseline" >/dev/null || return 1 ;;
    *) return 1 ;;
  esac
  trusted=$(mktemp -d) || return 1
  trap 'rm -rf -- "$trusted"' EXIT
  for file in architecture_impact architecture_governance_scope; do
    git cat-file blob "$baseline:.github/scripts/$file.py" > "$trusted/$file.py" || return 1
  done
  python3 -I - "$trusted" "$baseline" "$candidate" <<'PY'
import sys
sys.path.insert(0, sys.argv[1])
from architecture_governance_scope import verify
if not verify(*sys.argv[2:]):
    sys.exit(1)
print('GOVERNANCE_SCOPE_VERIFIED')
PY
)

# The verdict of this copy on BASELINE and CANDIDATE with the evidence it
# reads (MODE `ci`, the gate; `repro`, the reproducibility recipe): `docs`
# when this copy finds the tree of BASELINE qualified in full and the
# classifier says `docs`, and otherwise `full` and the first reason.
admit() {
  local mode=$1 baseline=$2 candidate=$3
  case "$mode" in
    ci) qualified_tree "$baseline" >/dev/null || {
          printf 'full\tno run of ci.yml qualified the tree of %s in full\n' "$baseline"
          return 0
        } ;;
    repro) repro_verified "$baseline" >/dev/null || {
          printf 'full\tno run of reproducibility.yml passed the whole recipe on the tree of %s\n' "$baseline"
          return 0
        } ;;
    *) printf 'full\tno evidence is named `%s`\n' "$mode"; return 0 ;;
  esac
  classify "$baseline" "$candidate"
}

# This file as BASELINE commits it, run with ARGS, with BASELINE's own legs
# file unless a test names one: the code that reads the evidence and the
# trees is the code of a qualified commit, never the candidate's. A baseline
# without the file, a call that fails, and an answer that is neither `docs`
# nor `full<TAB>reason` are `full`.
run_as() {
  local baseline=$1 script rows verdict
  shift
  script=$(mktemp)
  rows=$(mktemp)
  if ! git cat-file blob "$baseline:.github/ci-impact.sh" > "$script" 2>/dev/null; then
    rm -f "$script" "$rows"
    printf 'full\tthe baseline %s carries no classifier\n' "$baseline"
    return 0
  fi
  if [ -z "${LEXLEAN_CI_ROWS:-}" ]; then
    git cat-file blob "$baseline:.github/vv-rows.json" > "$rows" 2>/dev/null || : > "$rows"
  else
    cp "$LEXLEAN_CI_ROWS" "$rows"
  fi
  verdict=$(LEXLEAN_CI_ROWS=$rows bash "$script" "$@") \
    || verdict="full"$'\t'"the copy of $baseline failed"
  rm -f "$script" "$rows"
  case "$verdict" in
    docs | full$'\t'*) printf '%s\n' "$verdict" ;;
    *) printf 'full\tthe copy of %s gave no verdict\n' "$baseline" ;;
  esac
}

admit_as() { run_as "$2" admit "$1" "$2" "$3"; }

# `docs` when COMMIT is a merge whose tree is its second parent's and RUN is
# a run on that parent that passed the documentation route (`docs_run_of`);
# otherwise `full` and why.
reused() {
  local commit=$1 run=$2 parent found
  parent=$(git rev-parse --verify --quiet "$commit^2") || {
    printf 'full\t%s is no merge\n' "$commit"
    return 0
  }
  [ "$(git rev-parse "$commit^{tree}")" = "$(git rev-parse "$parent^{tree}")" ] || {
    printf 'full\t%s does not land the tree of its second parent\n' "$commit"
    return 0
  }
  found=$(docs_run_of "$parent") && [ "$found" = "$run" ] || {
    printf 'full\trun %s is not a run of %s that passed the documentation route\n' "$run" "$parent"
    return 0
  }
  printf 'docs\n'
}

# Whether a run of `reproducibility.yml` on COMMIT ran the whole recipe and
# passed: the `repro` job concluded `success` and its step `Reproduce every
# example` did too. A documentation route run never names that step as passed.
repro_run_of() {
  local commit=$1 runs id steps
  runs=$(completed_runs reproducibility.yml "$commit" '.') || return 1
  for id in $runs; do
    steps=$(repro_steps "$id") || continue
    if printf '%s\n' "$steps" | grep -xF $'Reproduce every example\tsuccess' >/dev/null; then
      printf '%s\n' "$id"
      return 0
    fi
  done
  return 1
}

# A run as above on COMMIT, or, while the commit is a merge whose tree is the
# tree of its second parent, on that parent, at most four merges down.
repro_verified() {
  local commit=$1 depth=0
  while :; do
    repro_run_of "$commit" && return 0
    [ "$depth" -lt 4 ] || return 1
    git rev-parse --verify --quiet "$commit^2" >/dev/null \
      || git fetch --quiet --depth=2 origin "$commit" 2>/dev/null || return 1
    git rev-parse --verify --quiet "$commit^2" >/dev/null || return 1
    [ "$(git rev-parse "$commit^{tree}")" = "$(git rev-parse "$commit^2^{tree}")" ] || return 1
    commit=$(git rev-parse "$commit^2")
    depth=$((depth + 1))
  done
}

# The first commit below HEAD, along first parents, that QUALIFIED (a
# function name) accepts, printed; nothing when none does. A commit LINEAGE
# accepts (its own push run passed the documentation route, or reused one) is
# walked through without counting: a line that lands documentation after
# documentation keeps its qualified baseline in reach. Any other commit
# counts, at most four of them, and at most 32 commits are walked whatever
# they are. The walk only proposes the baseline: the candidate is compared
# with that commit's whole tree by the baseline's own code (`admit-as`), so
# every commit between them is part of the difference, and evidence for an
# older tree never stands for a newer one.
first_qualified_ancestor() {
  local qualified=$1 lineage=${2:-} commit steps=0 walked=0
  commit=$(git rev-parse --verify --quiet 'HEAD^1') \
    || { git fetch --quiet --depth=6 origin "$(git rev-parse HEAD)" 2>/dev/null \
      && commit=$(git rev-parse --verify --quiet 'HEAD^1'); } || return 1
  while [ "$steps" -lt 4 ] && [ "$walked" -lt 32 ]; do
    if "$qualified" "$commit" >/dev/null; then
      printf '%s\n' "$commit"
      return 0
    fi
    if [ -z "$lineage" ] || ! "$lineage" "$commit" >/dev/null; then
      steps=$((steps + 1))
    fi
    walked=$((walked + 1))
    git rev-parse --verify --quiet "$commit^1" >/dev/null \
      || git fetch --quiet --depth=6 origin "$commit" 2>/dev/null || return 1
    commit=$(git rev-parse --verify --quiet "$commit^1") || return 1
  done
  return 1
}

# Whether a push run of `ci.yml` of this repository on COMMIT passed the
# documentation route (`docs_passed`) or reused one: the plan and the
# qualification passed and every other job was skipped.
docs_lineage() {
  local commit=$1 runs id names
  runs=$(completed_runs ci.yml "$commit" 'select(.event == "push")') || return 1
  for id in $runs; do
    names=$(run_jobs "$id") || continue
    if docs_passed "$names" || printf '%s\n' "$names" | awk -F'\t' '
      $1 == "plan" || $1 == "qualification" { if ($2 != "success") bad = 1; seen[$1]++; next }
      $2 != "skipped" { bad = 1 }
      END { exit bad || seen["plan"] != 1 || seen["qualification"] != 1 }'; then
      printf '%s\n' "$id"
      return 0
    fi
  done
  return 1
}

# Whether a push run of `reproducibility.yml` on COMMIT passed the
# documentation route: its step `Package the crate twice (documentation
# route)` passed.
repro_lineage() {
  local commit=$1 runs id steps
  runs=$(completed_runs reproducibility.yml "$commit" 'select(.event == "push")') || return 1
  for id in $runs; do
    steps=$(repro_steps "$id") || continue
    if printf '%s\n' "$steps" | grep -xF $'Package the crate twice (documentation route)\tsuccess' >/dev/null; then
      printf '%s\n' "$id"
      return 0
    fi
  done
  return 1
}

# Whether the event may take a route other than the full one: a ready pull
# request into a release line that is no release cut, or a push to a release
# line. `main` and a cut always run their whole recipe (§9.4, §30.3).
routable_event() {
  case "$event" in
    pull_request)
      case "$head" in cut/v*) return 1 ;; esac
      case "$base" in release/*) return 0 ;; esac
      return 1
      ;;
    push)
      case "$ref" in release/*) return 0 ;; esac
      return 1
      ;;
  esac
  return 1
}

repro_route() {
  local baseline verdict
  out=${GITHUB_OUTPUT:-/dev/stdout}
  summary=${GITHUB_STEP_SUMMARY:-/dev/null}
  if routable_event && baseline=$(first_qualified_ancestor repro_verified repro_lineage); then
    verdict=$(admit_as repro "$baseline" HEAD)
    if [ "$verdict" = docs ]; then
      printf 'route=docs\nbaseline=%s\n' "$baseline" >> "$out"
      printf 'Documentation route: the tree differs from the tree of %s, whose whole recipe passed, only in documentation paths. The crate is packaged twice instead; no example is rebuilt (receipt DOCS_ROUTE, never the whole recipe).\n' "$baseline" >> "$summary"
      return 0
    fi
    if [ "$event" = pull_request ] && [ "$(governance_admit "$baseline" HEAD repro)" = GOVERNANCE_SCOPE_VERIFIED ]; then
      printf 'route=governance\nbaseline=%s\n' "$baseline" >> "$out"
      printf 'Governance-only reproducibility against %s; not the whole recipe.\n' "$baseline" >> "$summary"
      return 0
    fi
    printf 'route=full\nbaseline=\n' >> "$out"
    printf 'The whole recipe: %s\n' "${verdict#full$'\t'}" >> "$summary"
    return 0
  fi
  printf 'route=full\nbaseline=\n' >> "$out"
  printf 'The whole recipe: no routable event, or no commit of the four below this one passed the whole recipe.\n' >> "$summary"
}

# Sourced (by `.github/ci-plan.sh`, for the walk and the baseline's
# classifier), it defines its functions and decides nothing.
[ "${BASH_SOURCE[0]}" = "$0" ] || return 0

case "${1:-}" in
  governance-admit)
    [ "$#" -eq 3 ] || exit 2
    repo=${REPO:?REPO names owner/name}
    governance_admit "$2" "$3"
    ;;
  governance-repro-admit)
    [ "$#" -eq 3 ] || exit 2
    repo=${REPO:?REPO names owner/name}
    governance_admit "$2" "$3" repro
    ;;
  classify)
    [ "$#" -eq 3 ] || { echo "usage: ci-impact.sh classify BASELINE CANDIDATE" >&2; exit 2; }
    classify "$2" "$3"
    ;;
  classify-as)
    [ "$#" -eq 3 ] || { echo "usage: ci-impact.sh classify-as BASELINE CANDIDATE" >&2; exit 2; }
    classify_as "$2" "$3"
    ;;
  admit)
    [ "$#" -eq 4 ] || { echo "usage: ci-impact.sh admit ci|repro BASELINE CANDIDATE" >&2; exit 2; }
    repo=${REPO:?REPO names owner/name}
    admit "$2" "$3" "$4"
    ;;
  admit-as)
    [ "$#" -eq 4 ] || { echo "usage: ci-impact.sh admit-as ci|repro BASELINE CANDIDATE" >&2; exit 2; }
    repo=${REPO:?REPO names owner/name}
    admit_as "$2" "$3" "$4"
    ;;
  reused)
    [ "$#" -eq 3 ] || { echo "usage: ci-impact.sh reused COMMIT RUN" >&2; exit 2; }
    repo=${REPO:?REPO names owner/name}
    reused "$2" "$3"
    ;;
  reused-as)
    [ "$#" -eq 4 ] || { echo "usage: ci-impact.sh reused-as BASELINE COMMIT RUN" >&2; exit 2; }
    repo=${REPO:?REPO names owner/name}
    run_as "$2" reused "$3" "$4"
    ;;
  verified-run)
    [ "$#" -eq 4 ] || { echo "usage: ci-impact.sh verified-run RUN whole|linux COMMIT" >&2; exit 2; }
    repo=${REPO:?REPO names owner/name}
    verified_run "$2" "$3" "$4"
    ;;
  repro-route)
    event=${EVENT:?EVENT names the workflow event}
    repo=${REPO:?REPO names owner/name}
    base=${BASE:-}
    head=${HEAD:-}
    ref=${REF:-}
    repro_route
    ;;
  *)
    echo "usage: ci-impact.sh classify|classify-as BASELINE CANDIDATE | admit|admit-as ci|repro BASELINE CANDIDATE | repro-route" >&2
    exit 2
    ;;
esac
