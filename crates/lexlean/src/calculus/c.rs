//! The `c-core` target (uncertified slice): C11 printed by the generic printer
//! from the C language module `language/c-1.2/CLanguage.lex.tex`. This file
//! holds no C: the rows and the runtime are the module's data.

use crate::artifact::content_id::{FramedHasher, Kappa};

use super::imperative;
use super::language::{embedded_bytes, Language, Printer, C_PATH};
use super::{Program, Ty};

/// The registry id of the target.
pub const TARGET: &str = "c-core";

/// The κ of the printed runtime: the module's runtime lines, each ended by a
/// newline, exactly as every package carries them.
///
/// # Errors
///
/// When the embedded module does not decode.
pub fn runtime_kappa() -> Result<Kappa, String> {
    let mut text = String::new();
    for line in Language::embedded_c()?.runtime() {
        text.push_str(line);
        text.push('\n');
    }
    Ok(Kappa::of(text.as_bytes()))
}

/// The digest of what renders `c-core`: the generic printer, this file and
/// the language module.
///
/// # Errors
///
/// When the module is not embedded.
pub fn renderer_digest() -> Result<Kappa, String> {
    let mut hasher = FramedHasher::new("lexlean-c-renderer-v0");
    hasher.frame("language.rs", include_bytes!("language.rs"));
    hasher.frame("c.rs", include_bytes!("c.rs"));
    hasher.frame("CLanguage.lex.tex", embedded_bytes(C_PATH)?);
    Ok(hasher.finish())
}

/// The external name of a package's export. C has one global namespace, so
/// it is `<package>_<root's last name>`, every other character an underscore.
#[must_use]
pub fn export_name(package: &str, root: &str) -> String {
    let last = root.rsplit('.').next().unwrap_or(root);
    format!("{package}_{last}").chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

/// The `c-core` translation unit of `entry`, exported as `name`.
///
/// # Errors
///
/// A reason when the program needs heap storage, or uses a construct the
/// module has no row for. A string, bytes or list has no `c-core` type row, so
/// the printer refuses it; a record that reaches itself is refused here, since
/// C holds records by value. A closure is a tagged record by value, as in
/// `rust-core`, so the core's heap bit on function values does not refuse it.
pub fn render(program: &Program, entry: u64, name: &str, program_kappa: &str) -> Result<String, String> {
    let core = imperative::lower(program)?;
    if core.records.iter().any(|record| record.indirect.iter().flatten().any(|boxed| *boxed)) {
        return Err("c-core realizes no heap storage, and this program has a record that holds itself".to_owned());
    }
    if let Some(ty) = self_holding_closure(&core) {
        return Err(format!("c-core realizes no heap storage, and a closure of {ty:?} captures a value holding its own type"));
    }
    Printer::new(Language::embedded_c()?, &core).module(program, entry, name, program_kappa)
}

/// A function type some closure of which captures a value that holds that
/// same type (directly, or through records, pairs, options, results or other
/// closures): by value it would contain itself.
fn self_holding_closure(core: &imperative::CoreProgram) -> Option<Ty> {
    use std::collections::{BTreeMap, BTreeSet};
    let key = |ty: &Ty| serde_json::to_string(ty).unwrap_or_default();
    // Each function type's captured types, from its dispatcher's closure arms.
    let mut captures: BTreeMap<String, (Ty, Vec<Ty>)> = BTreeMap::new();
    for function in core.functions.iter().skip(core.calculus) {
        let Some((_, ty)) = function.parameters.first() else { continue };
        let entry = captures.entry(key(ty)).or_insert_with(|| (ty.clone(), Vec::new()));
        for stmt in &function.body {
            if let imperative::Stmt::Switch { arms, .. } = stmt {
                for arm in arms {
                    if let imperative::ArmShape::Closure { function: closed, captured } = arm.shape {
                        if let Some(callee) = core.functions.get(closed as usize) {
                            entry.1.extend(callee.parameters.iter().take(captured).map(|(_, ty)| ty.clone()));
                        }
                    }
                }
            }
        }
    }
    fn holds(
        ty: &Ty,
        target: &str,
        core: &imperative::CoreProgram,
        captures: &BTreeMap<String, (Ty, Vec<Ty>)>,
        seen: &mut BTreeSet<String>,
    ) -> bool {
        let here = serde_json::to_string(ty).unwrap_or_default();
        if here == target {
            return true;
        }
        if !seen.insert(here.clone()) {
            return false;
        }
        match ty {
            Ty::Option { value } | Ty::List { element: value } => holds(value, target, core, captures, seen),
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                holds(a, target, core, captures, seen) || holds(b, target, core, captures, seen)
            }
            Ty::Adt { index } => core.adts.get(*index as usize).is_some_and(|adt| {
                adt.constructors.iter().flatten().any(|field| holds(field, target, core, captures, seen))
            }),
            Ty::Fn { .. } => captures
                .get(&here)
                .is_some_and(|(_, held)| held.iter().any(|capture| holds(capture, target, core, captures, seen))),
            _ => false,
        }
    }
    captures.iter().find_map(|(target, (ty, held))| {
        let mut seen = BTreeSet::new();
        held.iter().any(|capture| holds(capture, target, core, &captures, &mut seen)).then(|| ty.clone())
    })
}

#[cfg(test)]
mod tests {
    use super::{render, Language, Printer};
    use crate::calculus::{fixtures, imperative, Outcome, Ty};

    /// A C expression that holds when `a` and `b`, both of type `ty`, are equal
    /// (harness only: it knows the module's field names).
    fn equal(a: &str, b: &str, ty: &Ty) -> Option<String> {
        Some(match ty {
            Ty::Unit => "1".to_owned(),
            Ty::Bool | Ty::Nat | Ty::Int | Ty::Fixed { .. } | Ty::Ordering => format!("({a} == {b})"),
            Ty::Option { value } => {
                let inner = equal(&format!("{a}.value"), &format!("{b}.value"), value)?;
                format!("({a}.some == {b}.some && (!{a}.some || {inner}))")
            }
            Ty::Result { ok, error } => {
                let o = equal(&format!("{a}.ok"), &format!("{b}.ok"), ok)?;
                let e = equal(&format!("{a}.error"), &format!("{b}.error"), error)?;
                format!("({a}.is_error == {b}.is_error && ({a}.is_error ? {e} : {o}))")
            }
            Ty::Pair { left, right } => {
                let l = equal(&format!("{a}.fst"), &format!("{b}.fst"), left)?;
                let r = equal(&format!("{a}.snd"), &format!("{b}.snd"), right)?;
                format!("({l} && {r})")
            }
            _ => return None,
        })
    }

    /// Writes every fixture c-core can print, with a `main` that runs the
    /// fixture's arguments and checks its expected outcome, into the directory
    /// `LEXLEAN_C_SWEEP` names; a script compiles and runs them.
    #[test]
    #[ignore = "writes files; run with LEXLEAN_C_SWEEP=<dir>"]
    fn sweep_fixtures() {
        let Some(out) = std::env::var_os("LEXLEAN_C_SWEEP") else { return };
        let out = std::path::PathBuf::from(out);
        std::fs::create_dir_all(&out).expect("sweep directory");
        let language = Language::embedded_c().expect("the c-core module");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut report = Vec::new();
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let text = match render(&fixture.program, fixture.entry, "run", "blake3:test") {
                Ok(text) => text,
                Err(reason) => {
                    report.push(format!("{name}\trefused\t{reason}"));
                    continue;
                }
            };
            let core = imperative::lower(&fixture.program).expect("lowers");
            let printer = Printer::new(language, &core);
            let root = &fixture.program.functions[fixture.entry as usize];
            let fallible = core.functions[fixture.entry as usize].fallible;
            let args: Option<Vec<String>> =
                fixture.arguments.iter().zip(&root.types).map(|(value, ty)| printer.literal_text(value, ty).ok()).collect();
            let check = match (&fixture.expected, args) {
                (Outcome::Value { value, .. }, Some(args)) => {
                    let got = if fallible { "r.value.value" } else { "r.value" };
                    printer.literal_text(value, &root.result).ok().and_then(|expected| {
                        let eq = equal(got, &format!("({expected})"), &root.result)?;
                        let fine = if fallible { format!("!r.value.overflow && {eq}") } else { eq };
                        Some((args, fine))
                    })
                }
                (Outcome::Overflow { .. }, Some(args)) if fallible => Some((args, "r.value.overflow".to_owned())),
                _ => None,
            };
            let mut file = text;
            let kind = if let Some((args, fine)) = check {
                file.push_str("#include <stdio.h>\nint main(void) {\n");
                file.push_str(&format!("  const run_result r = run({});\n", args.join(", ")));
                file.push_str(&format!("  if (!r.refused && {fine}) {{ puts(\"pass\"); return 0; }}\n  puts(\"FAIL\");\n  return 1;\n}}\n"));
                "run"
            } else {
                "compile"
            };
            std::fs::write(out.join(format!("{name}.c")), file).expect("write");
            report.push(format!("{name}\t{kind}"));
        }
        std::fs::write(out.join("report.tsv"), report.join("\n") + "\n").expect("report");
    }
}
