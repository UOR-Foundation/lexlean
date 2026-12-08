#!/usr/bin/env bash
# What a run of ci.yml is (SPEC.md §9.4), decided from the event and the
# repository alone, before any job that costs a runner starts.
#
#   automatic draft PR event  workflow job guard skips plan (no runner).
#   manually dispatched draft honesty then the `rest` leg: a nonqualifying signal
#   pull request, ready, base honesty then the `rest` leg only, the same signal: only a pull
#   not main or release/*     request into a line can land on it
#   pull request, ready, base the whole gate, without the Intel macOS jobs
#   main or release/*         unless the head is a release cut (`cut/v*`) or
#                             the base is `main`
#   workflow_dispatch on the  planned as that pull request, by the rows above
#   head branch of one open   (`regenerate.yml` dispatches this after it
#   pull request              commits to the head)
#   workflow_dispatch, other  the whole gate
#   push to main or to a      the whole gate, unless the push is a merge whose
#   release line (§9.4)
#                             tree is the tree of its second parent and the
#                             whole gate passed on that parent as a pull
#                             request or dispatched run: then nothing, and the run says
#                             which run verified the tree; or when that run
#                             passed every job but the Intel macOS jobs it did
#                             not run, honesty and the Intel jobs only
#
# Why: a pull request is pushed to several times before its head is final, a
# merge of a head that already contains main lands that head's tree
# unchanged, and each of those runs started the whole gate (about 500
# runner-minutes on a pool of 20 shared jobs) for a tree whose verdict was
# known or was not going to be read. A pull request stacked on another feature
# branch is the same waste: it cannot land on a line, and the pull request that
# carries the stack into `main` or a release line runs the whole gate on the
# tree that lands.
#
# Intel macOS (§8.3) has about one hosted runner for this repository and the
# whole of its workload takes about three hours of it, so pull requests that
# each waited for it queued for six hours and more. A pull request into a line
# runs every other job and leaves the Intel jobs to the line: the push that
# lands it runs them on the tree it lands. A release cut, and a pull request
# into `main`, run them as part of their own gate, so the run a tag's evidence
# names (`release-gate.sh`) is still one run with every host.
#
# The documentation route (§9.4, #598). A ready pull request into a release
# line that is no release cut, a dispatch planned as one, and a push to a
# release line run honesty, the `docs` job and nothing else of the gate when
# `.github/ci-impact.sh`, as the qualified baseline commits it, finds that the
# tree differs from that baseline's only in documentation paths. The baseline
# is the first of the four first-parent commits below the one the run is for
# whose tree a run of this workflow qualified in full: the whole gate passed
# on it, or the whole gate but its Intel jobs passed on a pull request head of
# that tree and a push run of the commit passed honesty and the Intel jobs. A
# push that merges a head whose tree it equals, where that head passed the
# documentation route and the route still holds, runs nothing. `main`, a
# release cut, and every other change run the gate as above; the final
# `qualification` job names which receipt the run is, and a documentation
# route is never the whole gate for the plan, a dispatch or a release.
#
# Inputs, all from the environment: EVENT, DRAFT, BASE (the base branch of a
# pull request), HEAD (the head branch of a pull request), REPO, and REF (the
# branch a dispatch names). The jobs read `full`, `rows`, the rows' split below
# and `intel` from GITHUB_OUTPUT, and `qualification` reads `route` (the
# receipt the run must earn), `docs`, `baseline` and `verified`.
# `LEXLEAN_CI_ROWS` names the legs file when a test runs the script elsewhere.
set -euo pipefail

# A transient provider error must not immediately allocate the full gate.
source "$(dirname "${BASH_SOURCE[0]}")/scripts/ci-provider-read.sh"
# The walk to the qualified baseline and the call of the classifier the
# baseline commits; sourced, the file decides nothing.
source "$(dirname "${BASH_SOURCE[0]}")/ci-impact.sh"

rows_file=${LEXLEAN_CI_ROWS:-.github/vv-rows.json}
event=${EVENT:?EVENT names the workflow event}
draft=${DRAFT:-}
base=${BASE:-}
repo=${REPO:?REPO names owner/name}
ref=${REF:-}
head=${HEAD:-}
out=${GITHUB_OUTPUT:-/dev/stdout}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}

# The planned rows, split by the job that runs them: `honesty`; `fanout`, the
# legs of `vv`, which start when honesty passes; and `bootstrap`, the legs of
# `vv-bootstrap`, which start only when the bootstrap export has passed too.
# Started with the others, the 28 `bdd-bootstrap-*` legs of run 45437716141
# held their runners 595 of their 986.6 job-minutes waiting for that export
# (#603), and none of them is on the gate's critical path once it has arrived.
# The third argument says whether the Intel macOS jobs run (default: with the
# whole gate); then the route, and for a route that rests on another run, the
# qualified baseline and that run.
emit() {
  printf 'full=%s\nrows=%s\nhonesty=%s\nfanout=%s\nbootstrap=%s\nintel=%s\n' "$1" "$2" \
    "$(jq -c '[.[] | select(.part == "honesty")]' <<< "$2")" \
    "$(jq -c '[.[] | select(.part != "honesty" and (.part | startswith("bdd-bootstrap-") | not))]' <<< "$2")" \
    "$(jq -c '[.[] | select(.part | startswith("bdd-bootstrap-"))]' <<< "$2")" \
    "${3:-$1}" >> "$out"
  local route=${4:-}
  if [ -z "$route" ]; then
    if [ "$1" = true ]; then
      if [ "${3:-$1}" = true ]; then route=full; else route=linux; fi
    else
      route=none
    fi
  fi
  printf 'route=%s\ndocs=%s\nbaseline=%s\nverified=%s\n' "$route" \
    "$([ "$route" = docs ] && echo true || echo false)" "${5:-}" "${6:-}" >> "$out"
}

# The whole gate; INTEL (default true) says whether its Intel macOS jobs run.
whole_gate() {
  emit true "$(jq -c . "$rows_file")" "${2:-true}"
  printf '%s\n' "$1" >> "$summary"
}

# A pull request whose run carries the Intel macOS jobs: a release cut, whose
# run is the evidence of its tag, and a pull request into `main`.
intel_pull_request() {
  case "$head" in cut/v*) return 0 ;; esac
  [ "$base" = main ]
}

# The verified run of the second parent of HEAD, when HEAD is a merge of that
# parent with the same tree (MODE as for `full_run_of`).
verified_parent_run() {
  local parent
  parent=$(git rev-parse --verify --quiet 'HEAD^2') || { ci_reuse_note 'HEAD: no second parent available'; return 1; }
  [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$parent^{tree}")" ] || { ci_reuse_note 'HEAD: second-parent tree differs'; return 1; }
  # HEAD to its parent is the first of the four merges `release-gate.sh`
  # walks from the tagged commit.
  verified_tree_run "$parent" 1 "${1:-whole}"
}

# Whether the documentation route holds for HEAD: the classifier, as the
# qualified baseline commits it, says so (`.github/ci-impact.sh`). The
# baseline is kept in `impact_baseline`, and why the route does not hold in
# `impact_reason`; it is called directly, never in a subshell, to keep them.
impact_baseline=''
impact_reason=''
documentation_baseline() {
  local baseline verdict
  baseline=$(first_qualified_ancestor qualified_tree docs_lineage) || {
    impact_reason='no commit within reach below this one (four that are not documentation landings, 32 in all) has a tree the whole gate qualified'
    return 1
  }
  verdict=$(admit_as ci "$baseline" HEAD)
  if [ "$verdict" = docs ]; then
    impact_baseline=$baseline
    return 0
  fi
  impact_reason="against $baseline: ${verdict#full$'\t'}"
  return 1
}

# A governance route rests on a fully qualified tree and the scope checker
# that tree commits, never on a candidate's copy or its PR declarations.
governance_baseline() {
  local baseline candidate verdict trusted file
  impact_baseline=''
  baseline=$(first_qualified_ancestor qualified_tree docs_lineage) || return 1
  candidate=$(git rev-parse --verify 'HEAD^{commit}') || return 1
  trusted=$(mktemp -d) || return 1
  verdict=$(
    for file in architecture_impact architecture_governance_scope; do
      git cat-file blob "$baseline:.github/scripts/$file.py" > "$trusted/$file.py" || exit 1
    done
    # The existing scope classifier is deliberately broader than CI routing.
    # Only regular Markdown records and guides may take this narrower route.
    python3 -I - "$trusted" "$baseline" "$candidate" <<'PY'
import re
import subprocess
import sys

trusted, base, head = sys.argv[1:]
sys.path.insert(0, trusted)
from architecture_governance_scope import verify

raw = subprocess.check_output(['git', 'diff-tree', '-r', '--raw', '-z', '--no-renames', base, head, '--'])
records = raw.split(b'\0')
if records[-1] or len(records) < 3 or (len(records) - 1) % 2:
    sys.exit(1)
for meta, path in zip(records[:-1:2], records[1:-1:2]):
    if not re.fullmatch(rb':(?:100644 100644 [0-9a-f]+ [0-9a-f]+ M|000000 100644 [0-9a-f]+ [0-9a-f]+ A)', meta):
        sys.exit(1)
    if not re.fullmatch(rb'(?:README\.md|ARCHITECTURE_INDEX\.md|GOVERNANCE\.md|docs/README\.md|docs/(?:adr|architecture|guides)/(?:[A-Za-z0-9_][A-Za-z0-9_.-]*/)*[A-Za-z0-9_][A-Za-z0-9_.-]*\.md)', path):
        sys.exit(1)
    if any(p.endswith(b'.') or re.fullmatch(rb'(?:CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9])', p.split(b'.')[0].upper()) for p in path.split(b'/')):
        sys.exit(1)
# Refuse case-fold collisions, including directory aliases, in the candidate.
listing = subprocess.check_output(['git', 'ls-tree', '-r', '-z', '--name-only', head])
seen = {}
for path in listing.split(b'\0'):
    if not path:
        continue
    prefix = b''
    for part in path.split(b'/'):
        prefix += b'/' + part
        key = prefix.lower()
        if key in seen and seen[key] != prefix:
            sys.exit(1)
        seen[key] = prefix
if not verify(base, head):
    sys.exit(1)
print('GOVERNANCE_SCOPE_VERIFIED')
PY
  ) || verdict=''
  rm -rf -- "$trusted"
  [ "$verdict" = GOVERNANCE_SCOPE_VERIFIED ] || return 1
  impact_baseline=$baseline
}

# The documentation route, with its summary.
documentation_route() {
  emit false "$(jq -c '[.[] | select(.part == "honesty")]' "$rows_file")" false docs "$1"
  printf 'Documentation route (DOCS_ROUTE): the tree differs from the tree of %s, which the whole gate qualified, only in documentation paths (.github/ci-impact.sh as %s commits it). Honesty and the README cases run; no other gate job. This run is not the whole gate, and never stands for it.\n' "$1" "$1" >> "$summary"
}

# Whether this run's event may take the documentation route: a pull request
# into a release line that is no release cut, or a push to a release line.
# `main` and a cut run the whole gate (§9.4, §30.3).
routable() {
  case "$head" in cut/v*) return 1 ;; esac
  case "$1" in release/*) return 0 ;; esac
  return 1
}

# A pull request's run: honesty then `rest` for a draft or a stacked base,
# the whole gate for a ready pull request into a line.
pull_request_plan() {
  if [ "$draft" = true ]; then
    emit false "$(jq -c '[.[] | select(.part == "honesty" or .part == "rest")]' "$rows_file")"
    printf '%s\n' 'Draft pull request: honesty then the `rest` leg only. This run is not the gate; marking the pull request ready runs the whole gate.' >> "$summary"
  else
    case "$base" in
      # An unknown base is not known to be stacked: the whole gate.
      main | release/* | '')
        if routable "$base" && documentation_baseline; then
          documentation_route "$impact_baseline"
        elif routable "$base" && governance_baseline; then
          emit false '[]' false governance "$impact_baseline"
          printf '%s\n' 'Governance scope admitted; focused qualification required.' >> "$summary"
        elif intel_pull_request; then
          whole_gate 'Pull request ready for review: the whole gate.'
        else
          whole_gate 'Pull request ready for review: the whole gate but its Intel macOS jobs, which the push that lands it runs.' false
        fi
        if [ -n "$impact_reason" ]; then
          printf 'Not the documentation route: %s.
' "$impact_reason" >> "$summary"
        fi
        ;;
      *)
        emit false "$(jq -c '[.[] | select(.part == "honesty" or .part == "rest")]' "$rows_file")" false stacked
        printf 'Pull request into `%s`, which is neither `main` nor a release line: honesty then the `rest` leg only. A stacked pull request cannot land on a line; the pull request into `main` or a release line runs the whole gate.\n' "$base" >> "$summary"
        ;;
    esac
  fi
}

# The one open pull request of this repository whose head is the dispatched
# branch, as `draft<TAB>base`; nothing when there is none, several, or the
# list cannot be read.
dispatched_pull_request() {
  local found
  [ -n "$ref" ] || return 1
  found=$(gh api "repos/$repo/pulls?state=open&head=${repo%%/*}:$ref&per_page=2" \
    --jq ".[] | select(.head.repo.full_name == \"$repo\") | \"\(.draft)\t\(.base.ref)\"") || return 1
  [ -n "$found" ] && [ "$(printf '%s\n' "$found" | wc -l)" -eq 1 ] || return 1
  printf '%s\n' "$found"
}

case "$event" in
  pull_request)
    pull_request_plan
    ;;
  push)
    if found=$(verified_parent_run linux) && run=${found% *} && [ "${found##* }" = whole ]; then
      emit false '[]' false reuse '' "$run"
      printf 'This push merges a head whose tree it equals, and the whole gate passed on that head: run %s of %s. Nothing is run again.\n' "$run" "$repo" >> "$summary"
    elif [ -n "${found:-}" ] && [ "${found##* }" = linux ]; then
      emit false "$(jq -c '[.[] | select(.part == "honesty")]' "$rows_file")" true intel '' "$run"
      printf 'This push merges a head whose tree it equals, and run %s of %s passed the whole gate on it but the Intel macOS jobs: honesty and the Intel jobs only.\n' "$run" "$repo" >> "$summary"
    elif routable "$ref" && documentation_baseline; then
      baseline=$impact_baseline
      # The head this push merges passed the documentation route on the tree
      # the push lands, and the route still holds against a qualified
      # baseline: nothing is run again.
      if parent=$(git rev-parse --verify --quiet 'HEAD^2') \
        && [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$parent^{tree}")" ] \
        && run=$(docs_run_of "$parent"); then
        emit false '[]' false docs-reuse "$baseline" "$run"
        printf 'This push merges a head whose tree it equals, and run %s of %s passed the documentation route on it against %s, which still holds (DOCS_TREE_REUSE). Nothing is run again; this is not the whole gate.\n' "$run" "$repo" "$baseline" >> "$summary"
      else
        documentation_route "$baseline"
      fi
    else
      whole_gate 'Push: the whole gate.'
      if [ -n "$impact_reason" ]; then
        printf 'Not the documentation route: %s.\n' "$impact_reason" >> "$summary"
      fi
    fi
    ;;
  workflow_dispatch)
    if found=$(dispatched_pull_request); then
      draft=${found%%$'\t'*}
      base=${found#*$'\t'}
      head=$ref
      printf 'Dispatched on the head of an open pull request into `%s`: planned as that pull request.\n' "$base" >> "$summary"
      # A ready head whose tree a full run already verified (the line a cut
      # carries to `main`) is not verified again.
      if [ "$draft" != true ] && run=$(verified_tree_run "$(git rev-parse HEAD)"); then
        emit false '[]' false reuse '' "$run"
        printf 'The tree of this head is the tree run %s of %s verified as the whole gate. Nothing is run again.\n' "$run" "$repo" >> "$summary"
      else
        pull_request_plan
      fi
    else
      whole_gate 'Run on request: the whole gate.'
    fi
    ;;
  *)
    whole_gate 'Run on request: the whole gate.'
    ;;
esac
