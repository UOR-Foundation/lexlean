"""Run scoped refutation over generated arithmetic claims and their opposites.

    python3 refutation_corpus.py <lexlean> <claims.json> <template project>

Each claim is a closed statement over `Nat` with its truth. The true side of
every claim must verify. The false side must be refuted (LLV7019), claim by
claim, with nothing verified. A claim verified on both sides would be a
soundness failure, and the run stops there.
"""
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

BATCH = 20


def source(theorems):
    body = "".join(
        f"theorem{{\n  name: {name},\n  parameters: [],\n  statement: {statement},\n"
        "  proof: decide{},\n  axioms: []\n}\n\n"
        for name, statement in theorems
    )
    return (
        "\\begin{lexlean}{Main}\n\\useglossary{lexlean.std.nat@1.2.0}\n"
        "\\title{Natural number addition}\n\\begin{semanticmodule}\n"
        f"{body}\\end{{semanticmodule}}\n\\end{{lexlean}}\n"
    )


def verify(lexlean, template, theorems):
    with tempfile.TemporaryDirectory() as scratch:
        project = pathlib.Path(scratch) / "project"
        shutil.copytree(template, project, ignore=shutil.ignore_patterns(".lexlean", "expected"))
        config = project / "lexlean.toml"
        config.write_text(config.read_text().replace('language = "1.0"', 'language = "1.2"'))
        (project / "src/Main.lex.tex").write_text(source(theorems))
        subprocess.run([lexlean, "lock"], cwd=project, check=True, stdout=subprocess.DEVNULL)
        run = subprocess.run(
            [lexlean, "verify", "--diagnostic-format", "json"],
            cwd=project, capture_output=True, text=True,
        )
        verified = project / ".lexlean/verified"
        published = verified.is_dir() and any(verified.iterdir())
    return run.returncode, json.loads(run.stdout).get("diagnostics") or [], published


def main():
    lexlean, claims, template = sys.argv[1:]
    lexlean = str(pathlib.Path(lexlean).resolve())
    claims = json.loads(pathlib.Path(claims).read_text())
    sides = {"true": [], "false": []}
    for index, (claim, holds) in enumerate(claims):
        opposite = f"({claim} -> (0 = 1))"
        sides["true"].append((f"t{index:02}", claim if holds else opposite))
        sides["false"].append((f"f{index:02}", opposite if holds else claim))
    wrong = []
    counts = {"verified": 0, "refuted": 0}
    for side, theorems in sides.items():
        for start in range(0, len(theorems), BATCH):
            batch = theorems[start : start + BATCH]
            exit_code, diagnostics, published = verify(lexlean, template, batch)
            label = f"{side} {batch[0][0]}-{batch[-1][0]}"
            if side == "true":
                if exit_code == 0 and published and not diagnostics:
                    counts["verified"] += len(batch)
                else:
                    wrong.append((label, exit_code, diagnostics[:3]))
            elif exit_code == 0:
                sys.exit(f"SOUNDNESS: {label} verified a false claim")
            else:
                refuted = {
                    name for name, _ in batch for diagnostic in diagnostics
                    if diagnostic["code"] == "LLV7019" and f"`{name}`" in diagnostic["message"]
                }
                counts["refuted"] += len(refuted)
                if len(refuted) != len(batch) or len(diagnostics) != len(batch) or published:
                    wrong.append((label, exit_code, diagnostics[:3]))
            print(f"{label}: exit {exit_code}, {len(diagnostics)} diagnostics", flush=True)
    print(f"{counts['verified']} of {len(claims)} true sides verified")
    print(f"{counts['refuted']} of {len(claims)} false sides refuted")
    if wrong:
        sys.exit("unexpected:\n" + json.dumps(wrong, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
