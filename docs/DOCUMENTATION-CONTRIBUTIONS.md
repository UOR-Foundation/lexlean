# Contributing documentation

Documentation changes can use a smaller acceptance route on a release line
when the source baseline has already qualified. The route is governed by
[SPEC.md](../SPEC.md), section 9.4. This guide explains how to prepare a
documentation contribution; it does not change the acceptance contract.

## Prepare the change

- Edit an existing guide under `docs/`, or the root README, when correcting
  descriptive text. Keep links relative to the document that contains them.
- For a new Markdown guide under `docs/`, choose a portable ASCII file name
  and add exactly one guide row to the
  [documentation inventory](../.github/documentation-inventory.tsv). Record
  the readers of the guide. Do not change other inventory rows.
- When removing a guide, remove its inventory row and any remaining
  references to its file name. Check that nothing still consumes it.
- Keep compiler, specification, generated output, release, fixture and
  workflow changes separate from descriptive documentation. These inputs
  require the applicable full acceptance gate.

## Check the proposed tree

Commit the changes on a contribution branch. From the repository checkout,
use the exact intended target commit in place of BASE:

```sh
bash .github/ci-impact.sh classify-as BASE HEAD
python3 .github/scripts/check_documentation_inventory.py HEAD
```

The classification command must report `docs` for the smaller route.
Classification alone is not qualification: the hosted gate also establishes
that the baseline is qualified. An unknown or mixed change takes the full
route.

## Read the hosted result

Inspect CI and reproducibility for the exact contribution commit. A
documentation run includes planning, documentation checks, honesty and
qualification; the reproducibility workflow also records its route.
Confirm the documentation receipt rather than interpreting omitted proof
or native-host jobs as a full-gate pass. Do not merge a contribution whose
required checks have failed or whose acceptance evidence is missing.
After landing, check the result for the merged tree as well.

A documentation receipt applies only to its admitted tree. It does not
qualify a changed compiler, establish a release or replace the full
verification required by the specification.
