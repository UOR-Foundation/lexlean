#!/usr/bin/env python3
"""Reproduce governance scope from two independent Git object stores."""
import argparse
import subprocess
import tempfile
from pathlib import Path

def run(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("base")
    parser.add_argument("head")
    args=parser.parse_args()
    source=run("git","rev-parse","--show-toplevel").decode().strip()
    results=[]
    with tempfile.TemporaryDirectory() as temp:
        for n in ("first","second"):
            target=Path(temp)/n
            run("git","clone","--no-local","--no-checkout",source,str(target))
            run("git","fetch",source,args.base,args.head,cwd=target)
            trusted=Path(temp)/(n+"-trusted")
            trusted.mkdir()
            for name in ("architecture_impact","architecture_governance_scope"):
                (trusted/(name+".py")).write_bytes(run("git","show",args.base+":.github/scripts/"+name+".py",cwd=target))
            verdict=run("python3","-I","-c","import sys; sys.path.insert(0,sys.argv.pop(1)); import architecture_governance_scope as m; sys.exit(1) if not m.verify(*sys.argv[1:]) else None; print('GOVERNANCE_SCOPE_VERIFIED')",str(trusted),args.base,args.head,cwd=target)
            results.append((verdict,run("git","diff","--binary","--no-renames",args.base,args.head,cwd=target)))
    if results[0]!=results[1]:
        raise SystemExit("reproducibility mismatch")
    print("GOVERNANCE_SCOPE_REPRODUCED")

if __name__=="__main__":
    main()
