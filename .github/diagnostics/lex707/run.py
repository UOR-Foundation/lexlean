import pathlib, shutil, subprocess, os, json, sys
root=pathlib.Path.cwd()
out=pathlib.Path(os.environ["RUNNER_TEMP"])/"lex707-evidence"
out.mkdir(exist_ok=True)
binpath=root/"target/debug/lexlean"
fixtures=root/".github/diagnostics/lex707"
def run_case(phase,name,mutation=None):
    label=phase+"-"+name+("-"+mutation if mutation else "")
    evidence=out/label
    evidence.mkdir()
    project=pathlib.Path(os.environ["RUNNER_TEMP"])/("lex707-"+label)
    shutil.copytree(root/"examples/recursion",project,ignore=shutil.ignore_patterns("expected",".lexlean",".lake"))
    source=project/"src/Main.lex.tex"
    before=source.read_text()
    block=(fixtures/(name+".txt")).read_text()
    if mutation:
        original="(prim subtract number 2 : Nat) payload"
        assert block.count(original)==1
        block=block.replace(original,("(prim subtract number 1 : Nat) payload" if mutation=="wrong-evidence" else "number payload"))
    start=r"\begin{semanticmodule}"
    end=r"\end{semanticmodule}"
    assert before.count(start)==1 and before.count(end)==1
    prefix, rest=before.split(start,1)
    _, suffix=rest.split(end,1)
    source.write_text(prefix+start+"\n"+block+"\n"+end+suffix)
    shutil.copyfile(source,evidence/"Main.lex.tex")
    results={}
    for command in ["check","build","verify"]:
        try:
            p=subprocess.run([str(binpath),command],cwd=project,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=360)
            log,code=p.stdout,p.returncode
        except subprocess.TimeoutExpired as exc:
            log=(exc.stdout or b"").decode("utf-8",errors="replace") if isinstance(exc.stdout,bytes) else (exc.stdout or "")
            log+="\nDIAGNOSTIC TIMEOUT\n"
            code=124
        (evidence/(command+".log")).write_text(log)
        results[command]=code
        print(label,command,code,flush=True)
        if code: break
    generated=project/".lexlean"
    if generated.exists():
        for file in generated.rglob("*"):
            if file.is_file() and not file.is_symlink() and (file.suffix==".lean" or "attestation" in file.name or file.name in ("manifest.json","diagnostics.json")):
                dst=evidence/"generated"/file.relative_to(generated)
                dst.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(file,dst)
    (evidence/"status.json").write_text(json.dumps(results,sort_keys=True))
    return results
phase=sys.argv[1]
if phase=="baseline":
    results={name:run_case(phase,name) for name in ["closed","one","two"]}
elif phase=="experiment":
    results={name:run_case(phase,name) for name in ["closed","one","two"]}
    for name in ["one","two"]:
        for mutation in ["wrong-evidence","nondecreasing"]:
            results[name+"-"+mutation]=run_case(phase,name,mutation)
else: raise ValueError(phase)
(out/(phase+".json")).write_text(json.dumps(results,indent=2,sort_keys=True))
if phase=="experiment":
    assert all(results[name].get("verify")==0 for name in ["closed","one","two"]), "experiment did not verify all positives"
    assert all(results[name+"-"+mut].get("check",0)!=0 for name in ["one","two"] for mut in ["wrong-evidence","nondecreasing"]), "negative controls did not refuse at check"
