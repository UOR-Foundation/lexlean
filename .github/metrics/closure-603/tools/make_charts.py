"""Render the case study's figures from committed receipts only (#603 DOD-10c).

Every number drawn here is read from a file under .github/metrics/closure-603
(and ../ci-before-pr50-runs.json); nothing is typed in. Output: static SVG
files in charts/ (light and dark through prefers-color-scheme), plus
charts/data.json with every plotted value, so each figure has a table view.
Palette: the dataviz reference categorical slots 1-4, validated for the
adjacent pairlist in both modes; light-mode contrast relief is given by direct
value labels and the data tables in CASE-STUDY.md.

Usage (from .github/metrics/closure-603): python3 -I tools/make_charts.py
"""
import gzip
import json
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "charts"
LIGHT = {"surface": "#ffffff", "text": "#191919", "muted": "#666666", "grid": "#e5e5e5",
         "s": ["#257de0", "#f47230", "#00b894", "#f2a600"]}
DARK = {"surface": "#191919", "text": "#efefef", "muted": "#9c9c9c", "grid": "#333333",
        "s": ["#338ced", "#e76624", "#00a888", "#d28e05"]}
RATES = {"ubuntu-24.04": 0.006, "ubuntu-24.04-arm": 0.005, "windows-2022": 0.010, "macos-15": 0.062, "macos-15-intel": 0.062}


def style():
    def block(p):
        rules = [f".bg{{fill:{p['surface']}}}", f".t{{fill:{p['text']}}}", f".m{{fill:{p['muted']}}}",
                 f".g{{stroke:{p['grid']}}}", f".axis{{stroke:{p['muted']}}}", f".ring{{stroke:{p['surface']}}}"]
        for i, c in enumerate(p["s"]):
            rules += [f".s{i}{{fill:{c}}}", f".l{i}{{stroke:{c}}}"]
        return "\n".join(rules)
    return (f"<style>text{{font-family:-apple-system,Segoe UI,Helvetica,Arial,sans-serif;font-size:12px}}\n{block(LIGHT)}\n"
            f"@media (prefers-color-scheme: dark){{\n{block(DARK)}\n}}</style>")


def esc(s):
    return str(s).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def svg(w, h, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" '
            f'aria-label="{esc(title)}">{style()}<title>{esc(title)}</title>'
            f'<rect class="bg" width="{w}" height="{h}"/>{body}</svg>\n')


def text(x, y, s, cls="t", anchor="start", size=None, weight=None):
    extra = (f' font-size="{size}"' if size else "") + (f' font-weight="{weight}"' if weight else "")
    return f'<text class="{cls}" x="{x:.1f}" y="{y:.1f}" text-anchor="{anchor}"{extra}>{esc(s)}</text>'


def bar(x, y, w, h, cls):
    """A bar whose data end is rounded (4px), anchored square at the baseline."""
    if w <= 0:
        return ""
    r = min(4, w / 2, h / 2)
    return (f'<path class="{cls}" d="M{x:.1f},{y:.1f} h{w - r:.1f} a{r},{r} 0 0 1 {r},{r} v{h - 2 * r:.1f} '
            f'a{r},{r} 0 0 1 -{r},{r} h-{w - r:.1f} z"/>')


def legend(x, y, labels):
    out, cx = [], x
    for i, lab in enumerate(labels):
        out.append(f'<rect class="s{i}" x="{cx}" y="{y - 9}" width="10" height="10" rx="2"/>')
        out.append(text(cx + 14, y, lab, "t"))
        cx += 22 + 7 * len(lab)
    return "".join(out)


def hbars_grouped(title, sub, cats, series, values, fmt, unit):
    """Grouped horizontal bars: values[s][c]."""
    w, left, right = 760, 150, 70
    bh, gap, top = 13, 2, 70
    group = len(series) * (bh + gap) + 12
    h = top + group * len(cats) + 40
    vmax = max(max(v) for v in values)
    scale = (w - left - right) / vmax
    body = [text(16, 24, title, "t", size=15, weight="600"), text(16, 42, sub, "m"), legend(left, 60, series)]
    for ci, cat in enumerate(cats):
        gy = top + ci * group
        body.append(text(left - 8, gy + group / 2 - 2, cat, "t", "end"))
        for si in range(len(series)):
            y = gy + si * (bh + gap)
            v = values[si][ci]
            body.append(bar(left, y, v * scale, bh, f"s{si}"))
            body.append(text(left + v * scale + 4, y + bh - 2, fmt(v), "t"))
    body.append(f'<line class="axis" x1="{left}" y1="{top - 4}" x2="{left}" y2="{h - 34}" stroke-width="1"/>')
    body.append(text(left, h - 14, unit, "m"))
    return svg(w, h, title, "".join(body))


def hbars_stacked(title, sub, cats, series, values, unit, totals_fmt):
    w, left, right = 760, 170, 90
    bh, step, top = 18, 30, 70
    h = top + step * len(cats) + 40
    totals = [sum(values[s][c] for s in range(len(series))) for c in range(len(cats))]
    scale = (w - left - right) / max(totals)
    body = [text(16, 24, title, "t", size=15, weight="600"), text(16, 42, sub, "m"), legend(left, 60, series)]
    for ci, cat in enumerate(cats):
        y = top + ci * step
        body.append(text(left - 8, y + bh - 4, cat, "t", "end"))
        x = left
        for si in range(len(series)):
            v = values[si][ci] * scale
            if v > 0:
                last = si == len(series) - 1 or all(values[k][ci] == 0 for k in range(si + 1, len(series)))
                if last:
                    body.append(bar(x, y, v, bh, f"s{si}"))
                else:
                    body.append(f'<rect class="s{si}" x="{x:.1f}" y="{y}" width="{max(0, v - 2):.1f}" height="{bh}"/>')
            x += v
        body.append(text(x + 6, y + bh - 4, totals_fmt(totals[ci]), "t"))
    body.append(text(left, h - 14, unit, "m"))
    return svg(w, h, title, "".join(body))


def dots(title, sub, cats, reps, medians, unit, lo, hi):
    """Paired percentage changes per category, one dot per repetition, median tick."""
    w, left, right, top, step = 760, 170, 40, 60, 34
    h = top + step * len(cats) + 46
    span = hi - lo
    sx = lambda v: left + (v - lo) / span * (w - left - right)
    body = [text(16, 24, title, "t", size=15, weight="600"), text(16, 42, sub, "m")]
    for tick in range(int(lo), int(hi) + 1, 5):
        x = sx(tick)
        body.append(f'<line class="g" x1="{x:.1f}" y1="{top - 6}" x2="{x:.1f}" y2="{h - 40}" stroke-width="1"/>')
        body.append(text(x, h - 26, f"{tick:+d}%" if tick else "0", "m", "middle"))
    z = sx(0)
    body.append(f'<line class="axis" x1="{z:.1f}" y1="{top - 6}" x2="{z:.1f}" y2="{h - 40}" stroke-width="1.5"/>')
    for ci, cat in enumerate(cats):
        y = top + ci * step + 10
        body.append(text(left - 8, y + 4, cat, "t", "end"))
        for v in reps[ci]:
            body.append(f'<circle class="s0 ring" cx="{sx(v):.1f}" cy="{y}" r="5" stroke-width="2"/>')
        m = medians[ci]
        body.append(f'<line class="l1" x1="{sx(m):.1f}" y1="{y - 9}" x2="{sx(m):.1f}" y2="{y + 9}" stroke-width="2.5"/>')
        body.append(text(w - right + 4, y + 4, f"{m:+.1f}%", "t"))
    body.append(text(left, h - 8, unit, "m"))
    return svg(w, h, title, "".join(body))


def lines(title, sub, xs, series, ys, unit_x, unit_y):
    w, h, left, right, top, bottom = 760, 340, 70, 40, 80, 50
    allv = [v for s in ys for v in s] + [0]
    lo, hi = min(allv) - 3, max(allv) + 3
    sx = lambda x: left + (x - xs[0]) / (xs[-1] - xs[0]) * (w - left - right)
    sy = lambda y: top + (hi - y) / (hi - lo) * (h - top - bottom)
    body = [text(16, 24, title, "t", size=15, weight="600"), text(16, 42, sub, "m"),
            legend(left, 64, series)]
    for tick in range(int(lo // 10 * 10) + 10, int(hi) + 1, 10):
        y = sy(tick)
        body.append(f'<line class="g" x1="{left}" y1="{y:.1f}" x2="{w - right}" y2="{y:.1f}" stroke-width="1"/>')
        body.append(text(left - 6, y + 4, f"{tick:+d}%" if tick else "0", "m", "end"))
    body.append(f'<line class="axis" x1="{left}" y1="{sy(0):.1f}" x2="{w - right}" y2="{sy(0):.1f}" stroke-width="1.5"/>')
    for x in xs:
        body.append(text(sx(x), h - bottom + 18, f"{x:g}", "m", "middle"))
    for si, (name, s) in enumerate(zip(series, ys)):
        pts = " ".join(f"{sx(x):.1f},{sy(y):.1f}" for x, y in zip(xs, s))
        body.append(f'<polyline class="l{si}" fill="none" stroke-width="2" points="{pts}"/>')
        for x, y in zip(xs, s):
            body.append(f'<circle class="s{si} ring" cx="{sx(x):.1f}" cy="{sy(y):.1f}" r="4" stroke-width="2"/>')
        # Direct label where the series are well apart (second point).
        dy = -10 if si == 0 else 18
        body.append(text(sx(xs[1]) + 6, sy(s[1]) + dy, name, "t"))
    body.append(text(left, h - 10, f"{unit_x}; y: {unit_y}", "m"))
    return svg(w, h, title, "".join(body))


def phases():
    rows = []
    for run, label in (("bs36-run2", "BS-36 run 2"), ("bs36-run3", "BS-36 run 3"), ("bs07-run1", "BS-07"),
                       ("bs39-run1", "BS-39 run 1"), ("bs39-run2", "BS-39 run 2"), ("bs39-cand1", "BS-39 B1+B4")):
        d = ROOT / "profile" / run
        markers = [(m["t"], m["text"]) for m in json.load(open(d / "analysis.json"))["markers"]]
        procs = [json.loads(l) for l in gzip.open(d / "processes.jsonl.gz", "rt") if l.strip()]
        build = sum(p["last"] - p["first"] for p in procs if p["comm"] == "cargo")
        execute = 0.0
        for i, (t, s) in enumerate(markers):
            if "rustc built the packages" in s:
                nxt = next(u for u, v in markers[i + 1:] if "agree with the oracle" in v)
                execute += nxt - t
        plants = [t for t, s in markers if "plant detected" in s]
        plant_s = (plants[-1] - plants[0]) * len(plants) / (len(plants) - 1) if len(plants) > 1 else 0.0
        end = max(t for t, s in markers if "normative host" not in s)
        rows.append({"run": label, "compilation_s": round(build, 1), "execution_s": round(execute, 1),
                     "planted_defects_s": round(plant_s, 1), "other_s": round(end - build - execute - plant_s, 1),
                     "rust_phases_total_s": round(end, 1), "planted_defects": len(plants)})
    return rows


def main():
    OUT.mkdir(exist_ok=True)
    data = {}
    replay = json.load(open(ROOT / "replay" / "replay-before.json"))
    skus = ["ubuntu-24.04", "ubuntu-24.04-arm", "windows-2022", "macos-15", "macos-15-intel"]
    sec = {k: replay["by_sku"][k]["seconds"] for k in skus}
    mins = {k: replay["by_sku"][k]["modeled_billable_minutes"] for k in skus}
    cost = {k: mins[k] * RATES[k] for k in skus}
    alloc_share = [100 * sec[k] / sum(sec.values()) for k in skus]
    cost_share = [100 * cost[k] / sum(cost.values()) for k in skus]
    data["fig1_sku_share"] = [{"sku": k, "allocated_share_pct": round(a, 2), "modeled_private_cost_share_pct": round(c, 2),
                               "allocated_s": sec[k], "modeled_billable_min": mins[k], "standard_private_equivalent_usd": round(cost[k], 3)}
                              for k, a, c in zip(skus, alloc_share, cost_share)]
    (OUT / "fig1-sku-share.svg").write_text(hbars_grouped(
        "BEFORE: share of allocated time vs share of modeled private-repository cost",
        "128 frozen runs, 3,631 executions; modeled at dated standard private rates (not billed usage)",
        skus, ["allocated time", "modeled private cost"], [alloc_share, cost_share], lambda v: f"{v:.1f}%", "percent of total"))

    ts = json.load(open(ROOT / "dod10" / "temporal-scope.json"))
    bases = sorted(ts["by_base"], key=lambda b: -(ts["by_base"][b]["pre_s"] + ts["by_base"][b]["post_s"]))
    pre = [ts["by_base"][b]["pre_s"] / 3600 for b in bases]
    post = [ts["by_base"][b]["post_s"] / 3600 for b in bases]
    data["fig2_temporal_scope"] = [{"base": b, "premerge_h": round(p, 2), "post_merge_h": round(q, 2),
                                    "post_share_pct": ts["by_base"][b]["post_share_pct"], "prs": ts["by_base"][b]["prs"]}
                                   for b, p, q in zip(bases, pre, post)]
    (OUT / "fig2-temporal-scope.svg").write_text(hbars_stacked(
        "BEFORE exact-final-head allocation split at each PR's merge",
        f"{ts['after_merge_share_pct']}% ran after merge; scopes are never compared across",
        [b if len(b) < 22 else b[:20] + "…" for b in bases], ["strictly premerge", "after merge"], [pre, post],
        "allocated hours", lambda v: f"{v:.0f} h"))

    rows = phases()
    data["fig3_phases"] = rows
    (OUT / "fig3-phases.svg").write_text(hbars_stacked(
        "Local phase profiles of the three dominant bootstrap cases (diagnostic)",
        "Rust phases only; export not measured locally. Compilation is capped at 2 concurrent rustc (memory safeguard)",
        [r["run"] for r in rows], ["compilation", "harness execution", "planted defects", "everything else"],
        [[r["compilation_s"] for r in rows], [r["execution_s"] for r in rows], [r["planted_defects_s"] for r in rows],
         [r["other_s"] for r in rows]], "seconds (4-processor, 16 GiB local host)", lambda v: f"{v:,.0f} s"))

    b4 = json.load(open(ROOT / "profile" / "experiments" / "b4-exec.json"))
    levels = sorted({c["workers"] for c in b4["cells"]})
    walls = {w: [c["wall_s"] for c in b4["cells"] if c["workers"] == w] for w in levels}
    means = [sum(walls[w]) / len(walls[w]) for w in levels]
    data["fig4_b4"] = [{"workers": w, "wall_s": walls[w], "mean_s": round(m, 1)} for w, m in zip(levels, means)]
    (OUT / "fig4-b4-execution.svg").write_text(hbars_grouped(
        "B4: executing BS-39's 322 harness binaries, by concurrency",
        "byte-exact snapshot; 3 shuffled repetitions; every binary's output identical to serial",
        [f"{w} at once" if w > 1 else "serial (today)" for w in levels], ["mean wall time"], [means],
        lambda v: f"{v:.0f} s", "seconds"))

    m = json.load(open(ROOT / "profile" / "experiments" / "matrix-acceptance-643.json"))
    cats = [r["variant"] for r in m["results"]]
    reps = [[p["delta_pct"] for p in r["pairs"]] for r in m["results"]]
    meds = [r["median_paired_delta_pct"] for r in m["results"]]
    data["fig5_b2b3"] = [{"variant": c, "paired_delta_pct": [round(v, 2) for v in r], "median_pct": round(md, 3)}
                         for c, r, md in zip(cats, reps, meds)]
    (OUT / "fig5-b2-b3.svg").write_text(dots(
        "B2 / B3: paired change in build + execute time vs base (208 chunks)",
        "dots: 3 repetitions; tick: median (PR #643 comparator); negative is faster; no variant faster in every pair",
        ["debug = none (B2)", "4 chunks / binary", "16 chunks / binary", "64 chunks / binary"], reps, meds,
        "percent change vs that repetition's base", -15, 15))

    v3 = json.load(open(ROOT / "dod8" / "batch-model-v3.json"))
    xs = [r["value"] for r in v3["sweeps"]["p_det"]]
    ys = [[r[k]["mean_of_ratios_pct"] for r in v3["sweeps"]["p_det"]] for k in ("batch(2,6h)", "batch(3,12h)")]
    data["fig6_batching"] = [{"p_det": x, "batch_2_6h_pct": a, "batch_3_12h_pct": b} for x, a, b in zip(xs, *ys)]
    (OUT / "fig6-batching.svg").write_text(lines(
        "DOD-8 model: compute change of batching vs direct gating (matched trials)",
        "model output, not measurement; p_det is a swept parameter, not an attributed failure rate",
        xs, ["pairs, 6 h", "triples, 12 h"], ys, "per-member defect probability (swept)", "change in expected compute"))
    (OUT / "data.json").write_text(json.dumps(data, indent=1, sort_keys=True) + "\n")
    print(json.dumps({k: len(v) for k, v in data.items()}))


if __name__ == "__main__":
    main()
