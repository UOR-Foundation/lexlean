#!/usr/bin/env bash
# The final qualification of a run of `ci.yml` (SPEC.md §9.4, #598): what the
# run is evidence of, decided from the plan's outputs and the result of every
# other job, and refused unless every job the plan's route expects passed and
# every job it does not expect was skipped.
#
# A required check that is skipped reads as passed, and a skipped job is not
# a verified one. This job therefore runs always (but on a draft, which
# allocates nothing), so a missing, failed, cancelled or unexpected result
# fails it, and it writes the receipt the run earned. Only FULL_GATE is the
# whole gate; every other receipt says what it is and stands for nothing
# more.
#
#   route       receipt               expected to pass            the rest
#   full        FULL_GATE             every job                   -
#   linux       LINUX_GATE            every job but Intel         Intel skipped
#   intel       INTEL_COMPLETION      honesty and the Intel jobs  skipped
#   docs        DOCS_ROUTE            honesty and docs            skipped
#   governance  GOVERNANCE_ROUTE     docs (focused governance)  skipped
#   stacked     DEVELOPMENT_SIGNAL    honesty and vv (`rest`)     skipped
#   reuse       VERIFIED_TREE_REUSE   nothing                     skipped
#   docs-reuse  DOCS_TREE_REUSE       nothing                     skipped
#
# Inputs, from the environment: NEEDS (`toJSON(needs)`), and the plan's
# outputs ROUTE, FULL, INTEL, DOCS, BASELINE and VERIFIED. The receipt is
# written to RECEIPT (default `ci-evidence/qualification.json`) and to the
# step summary.
set -euo pipefail

needs=${NEEDS:?NEEDS is the JSON of the needs context}
route=${ROUTE:-}
full=${FULL:-}
intel=${INTEL:-}
docs=${DOCS:-}
baseline=${BASELINE:-}
verified=${VERIFIED:-}
receipt_file=${RECEIPT:-ci-evidence/qualification.json}
summary=${GITHUB_STEP_SUMMARY:-/dev/null}

# Every job of `ci.yml` but this one. A job added to the workflow and not
# here, or named here and not needed by this job, fails the run: the set is
# read, never assumed (RP-14 reads the same set from the workflow).
jobs=(plan honesty bootstrap-export vv vv-bootstrap atlas-prefix atlas-cert4 atlas-l1
  atlas-census-tail atlas-cert4-replay atlas-closure atlas-l3 atlas-join
  intel-construction intel-part intel-join windows-part windows-join macos-part
  macos-join linux-arm-part linux-arm-join docs)
intel_jobs=(intel-construction intel-part intel-join)

refuse() {
  printf 'qualification refused: %s\n' "$1" >&2
  printf 'Qualification refused (route `%s`): %s\n' "$route" "$1" >> "$summary"
  exit 1
}

jq -e 'type == "object"' <<< "$needs" >/dev/null 2>&1 || refuse 'the needs context is not an object'
present=$(jq -r 'keys[]' <<< "$needs" | sort)
wanted=$(printf '%s\n' "${jobs[@]}" | sort)
[ "$present" = "$wanted" ] || refuse "the jobs this job needs are not exactly the jobs of the gate: $(diff <(printf '%s\n' "$wanted") <(printf '%s\n' "$present") | grep '^[<>]' | tr '\n' ' ')"

result() { jq -r --arg job "$1" '.[$job].result // "missing"' <<< "$needs"; }

# Every route expects the plan to have passed: it is in every list below.

# The receipts the event may earn, from GitHub's own context and not from the
# plan: a plan that misread the event (a release line taken for a stacked
# base, `main` for a line) is refused here. A pull request into `main` and a
# release cut earn only the whole gate; a ready pull request into a release
# line the whole gate without Intel or the documentation route; a push to a
# release line those, an Intel completion or a reuse; a push to `main` the
# whole gate, an Intel completion or a reuse; a dispatch, as the pull request
# whose head it names; any other event only the whole gate. A stacked pull
# request cannot land on a line and may earn its development signal.
event=${EVENT:-}
pr_base=${PR_BASE:-}
pr_head=${PR_HEAD:-}
ref=${REF:-}
stacked_base() { case "$1" in main | release/* | '') return 1 ;; esac; return 0; }
case "$event" in
  pull_request)
    case "$pr_head" in cut/v*) allowed='FULL_GATE' ;; *)
      if [ "$pr_base" = main ]; then allowed='FULL_GATE'
      elif stacked_base "$pr_base"; then allowed='DEVELOPMENT_SIGNAL LINUX_GATE FULL_GATE DOCS_ROUTE'
      elif [[ "$pr_base" == release/* ]]; then allowed='LINUX_GATE DOCS_ROUTE GOVERNANCE_ROUTE'
      else allowed='LINUX_GATE DOCS_ROUTE'; fi ;;
    esac
    ;;
  push)
    case "$ref" in
      release/*) allowed='FULL_GATE VERIFIED_TREE_REUSE INTEL_COMPLETION DOCS_ROUTE DOCS_TREE_REUSE' ;;
      *) allowed='FULL_GATE VERIFIED_TREE_REUSE INTEL_COMPLETION' ;;
    esac
    ;;
  workflow_dispatch)
    # The base of the pull request a dispatch is planned as is read from the
    # provider; one that cannot be read is no stacked base.
    dispatched_base=$(gh api "repos/${REPO:-}/pulls?state=open&head=${REPO%%/*}:$ref&per_page=2" \
      --jq "[.[] | select(.head.repo.full_name == \"${REPO:-}\")] | if length == 1 then .[0].base.ref else \"\" end" 2>/dev/null) || dispatched_base=''
    case "$ref" in cut/v*) allowed='FULL_GATE VERIFIED_TREE_REUSE' ;; *)
      if [ -z "$dispatched_base" ] || [ "$dispatched_base" = main ]; then allowed='FULL_GATE VERIFIED_TREE_REUSE'
      elif stacked_base "$dispatched_base"; then allowed='DEVELOPMENT_SIGNAL LINUX_GATE FULL_GATE DOCS_ROUTE VERIFIED_TREE_REUSE'
      elif [[ "$dispatched_base" == release/* ]]; then allowed='LINUX_GATE FULL_GATE DOCS_ROUTE GOVERNANCE_ROUTE VERIFIED_TREE_REUSE'
      else allowed='LINUX_GATE FULL_GATE DOCS_ROUTE VERIFIED_TREE_REUSE'; fi ;;
    esac
    ;;
  *) allowed='FULL_GATE' ;;
esac

# The jobs the route expects to pass; every other job must be skipped.
case "$route" in
  full)
    [ "$full" = true ] && [ "$intel" = true ] && [ "$docs" = false ] || refuse 'route `full` without full, intel and no docs'
    receipt=FULL_GATE
    expected=("${jobs[@]}")
    ;;
  linux)
    [ "$full" = true ] && [ "$intel" = false ] && [ "$docs" = false ] || refuse 'route `linux` without full, or with intel or docs'
    receipt=LINUX_GATE
    expected=()
    for job in "${jobs[@]}"; do
      case " ${intel_jobs[*]} " in *" $job "*) ;; *) expected+=("$job") ;; esac
    done
    ;;
  intel)
    [ "$full" = false ] && [ "$intel" = true ] && [ "$docs" = false ] || refuse 'route `intel` with full or docs, or without intel'
    receipt=INTEL_COMPLETION
    expected=(plan honesty "${intel_jobs[@]}")
    ;;
  docs)
    [ "$full" = false ] && [ "$intel" = false ] && [ "$docs" = true ] && [ -n "$baseline" ] \
      || refuse 'route `docs` with full or intel, without docs, or without a baseline'
    receipt=DOCS_ROUTE
    expected=(plan honesty docs)
    ;;
  governance)
    [ "$full" = false ] && [ "$intel" = false ] && [ "$docs" = false ] && [ -z "$verified" ] \
      && [[ "$baseline" =~ ^[0-9a-f]{40}$ ]] || refuse 'invalid governance route outputs'
    receipt=GOVERNANCE_ROUTE
    expected=(plan docs)
    impact="$(dirname "${BASH_SOURCE[0]}")/../ci-impact.sh"
    git fetch --quiet --no-tags origin "$baseline" || refuse 'governance baseline unavailable'
    verdict=$(bash "$impact" governance-admit "$baseline" HEAD) || refuse 'governance scope or full baseline evidence refused'
    [ "$verdict" = GOVERNANCE_SCOPE_VERIFIED ] || refuse 'invalid governance scope verdict'
    ;;
  stacked)
    [ "$full" = false ] && [ "$intel" = false ] && [ "$docs" = false ] || refuse 'route `stacked` with full, intel or docs'
    receipt=DEVELOPMENT_SIGNAL
    # The `rest` leg is a leg of `vv`; no bootstrap leg runs, so
    # `vv-bootstrap` is skipped with the export.
    expected=(plan honesty vv)
    ;;
  reuse | docs-reuse)
    [ "$full" = false ] && [ "$intel" = false ] && [ "$docs" = false ] && [ -n "$verified" ] \
      || refuse "route \`$route\` with full, intel or docs, or without the run it rests on"
    [ "$route" = reuse ] || [ -n "$baseline" ] || refuse 'route `docs-reuse` without a baseline'
    receipt=VERIFIED_TREE_REUSE
    [ "$route" = reuse ] || receipt=DOCS_TREE_REUSE
    expected=(plan)
    ;;
  *)
    refuse "the plan names no known route: \`$route\`"
    ;;
esac
case " $allowed " in
  *" $receipt "*) ;;
  *) refuse "a \`${event:-unnamed}\` event (base \`${pr_base:-${dispatched_base:-}}\`, head \`${pr_head:-$ref}\`) may earn only $allowed, not $receipt" ;;
esac

# A run that rests on another run's whole gate is read again here: the run it
# names must have passed on this tree (`ci-impact.sh verified-run`). The copy
# that reads it is this tree's, which is the tree that run verified.
if [ "$route" = reuse ] || [ "$route" = intel ]; then
  impact="$(dirname "${BASH_SOURCE[0]}")/../ci-impact.sh"
  mode=whole
  [ "$route" = reuse ] || mode=linux
  verdict=$(bash "$impact" verified-run "$verified" "$mode" HEAD 2>/dev/null) || verdict=full
  [ "$verdict" = docs ] || refuse "the run this one rests on is not admitted: ${verdict#full$'\t'}"
fi

# A run that rests on the documentation route is admitted again here, by the
# code of its baseline (`.github/ci-impact.sh admit-as`, `reused-as`), not by
# the plan that chose the route: a change to the plan that routed itself
# fails here, because its tree differs from the baseline's in more than
# documentation. A provider or history that cannot be read refuses.
if [ "$route" = docs ] || [ "$route" = docs-reuse ]; then
  impact="$(dirname "${BASH_SOURCE[0]}")/../ci-impact.sh"
  git rev-parse --verify --quiet "$baseline^{commit}" >/dev/null \
    || git fetch --quiet --depth=2 origin "$baseline" 2>/dev/null || true
  verdict=$(bash "$impact" admit-as ci "$baseline" HEAD 2>/dev/null) || verdict=full
  [ "$verdict" = docs ] || refuse "the baseline $baseline does not admit this tree: ${verdict#full$'\t'}"
  if [ "$route" = docs-reuse ]; then
    git rev-parse --verify --quiet 'HEAD^2' >/dev/null \
      || git fetch --quiet --depth=2 origin "$(git rev-parse HEAD)" 2>/dev/null || true
    verdict=$(bash "$impact" reused-as "$baseline" HEAD "$verified" 2>/dev/null) || verdict=full
    [ "$verdict" = docs ] || refuse "the reused run is not admitted: ${verdict#full$'\t'}"
  fi
fi

for job in "${jobs[@]}"; do
  got=$(result "$job")
  case " ${expected[*]} " in
    *" $job "*) [ "$got" = success ] || refuse "\`$job\` concluded $got; the route expects success" ;;
    *) [ "$got" = skipped ] || refuse "\`$job\` concluded $got; the route expects it skipped" ;;
  esac
done

mkdir -p "$(dirname "$receipt_file")"
classifier=''
[ -z "$baseline" ] || classifier=$(git rev-parse --verify --quiet "$baseline:.github/ci-impact.sh" || true)
if [ "$route" = governance ]; then
  classifier=$(git rev-parse --verify "$baseline:.github/scripts/architecture_governance_scope.py") || refuse 'missing scope verifier identity'
fi
jq -n --arg receipt "$receipt" --arg route "$route" --arg baseline "$baseline" \
  --arg classifier "$classifier" --arg event "$event" \
  --arg verified "$verified" --arg sha "${GITHUB_SHA:-}" --arg run "${GITHUB_RUN_ID:-}" \
  --arg attempt "${GITHUB_RUN_ATTEMPT:-}" --argjson needs "$needs" '
  {schema: "lexlean/ci-qualification/1", receipt: $receipt, route: $route,
   whole_gate: ($receipt == "FULL_GATE"), event: $event, baseline: $baseline,
   baseline_classifier_blob: $classifier, verified_run: $verified,
   sha: $sha, run: $run, attempt: $attempt,
   jobs: ($needs | with_entries(.value = .value.result))}' > "$receipt_file"
printf 'Qualification: **%s** (route `%s`)%s%s%s. Only FULL_GATE is the whole gate.\n' "$receipt" "$route" \
  "${baseline:+, against the qualified baseline $baseline}" \
  "${classifier:+, admitted by its classifier blob $classifier}" "${verified:+, resting on run $verified}" >> "$summary"
printf 'qualification: %s\n' "$receipt"
