//! The `c-core` target (uncertified slice): C11 printed by the generic printer
//! from the C language module `language/c-1.2/CLanguage.lex.tex`. This file
//! holds no C: the rows and the runtime are the module's data.

use crate::artifact::content_id::Kappa;

use super::imperative;
use super::language::{language_target, Language, PackageRequest, Printer};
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

/// The runtime's κ-label and the κ-label of the target's own source, this
/// file (the language-target row). The table adds the generic printer, the
/// lowering and the language module, and keeps the result for the process.
///
/// # Errors
///
/// When the embedded module does not decode.
pub fn descriptor_kappas() -> Result<(Kappa, Kappa), String> {
    Ok((runtime_kappa()?, Kappa::of(include_bytes!("c.rs"))))
}

/// The external name of a package's export. C has one global namespace, so
/// it is `<package>_<export>`, every other character an underscore: one root
/// per package makes it unique among packages linked together.
#[must_use]
pub fn export_name(package: &str, export: &str) -> String {
    format!("{package}_{export}")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// The `c-core` translation unit of `entry`, exported as `name`.
///
/// # Errors
///
/// A reason when the program needs heap storage, or uses a construct the
/// module has no row for. The core's heap bit decides heap storage: a string,
/// bytes, a list, a record that holds itself, or a function type some closure
/// of which captures one of those. A closure that captures its own function
/// type is refused here too, since C holds closures by value.
pub fn render(
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
) -> Result<String, String> {
    render_with(Language::embedded_c()?, program, entry, name, program_kappa)
}

/// As [`render`], with a given C module: the conformance case prints with
/// planted copies of it.
///
/// # Errors
///
/// As [`render`].
pub fn render_with(
    language: &Language,
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
) -> Result<String, String> {
    let core = lower(program)?;
    Printer::new(language, &core).module(program, entry, name, program_kappa)
}

/// The core program of `program`, refused when `c-core` cannot hold it.
///
/// # Errors
///
/// As [`render`].
pub fn lower(program: &Program) -> Result<imperative::CoreProgram, String> {
    let core = imperative::lower(program)?;
    admit(&core)?;
    Ok(core)
}

/// Refuses a core program `c-core` cannot hold.
///
/// # Errors
///
/// As [`render`].
pub fn admit(core: &imperative::CoreProgram) -> Result<(), String> {
    if core.functions.iter().any(|function| function.heap)
        || core.records.iter().any(|record| record.heap)
    {
        return Err(
            "c-core realizes no heap storage, and this program holds or builds some".to_owned(),
        );
    }
    if let Some(ty) = self_holding_closure(core) {
        return Err(format!("c-core realizes no heap storage, and a closure of {ty:?} captures a value holding its own type"));
    }
    Ok(())
}

/// The flags every printed package is held to: the C11 subset, warning-free.
pub const FLAGS: &str =
    "-std=c11 -pedantic -Wall -Wextra -Wconversion -Wsign-conversion -Wshadow -Werror";

/// The files of a `c-core` package (the language-target row's `package`):
/// `src/<name>.c` (runtime, program, export: one translation unit),
/// `include/<name>.h` (the types the export names and its prototype) and
/// `provenance.json` (`lexlean/c-provenance/1`). The caller adds
/// `lexlean-package.json`.
///
/// # Errors
///
/// As [`render`].
pub fn package(request: &PackageRequest<'_>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let (program, entry, label) = (request.program, request.entry, request.program_kappa);
    // The root is lowered once for every language target: read that lowering.
    let core = &request.lowered.core;
    admit(core)?;
    let language = Language::embedded_c()?;
    let name = export_name(request.name, request.export);
    let (runtime, renderer) = language_target(TARGET)
        .map_or_else(|| Err(format!("no language target `{TARGET}`")), Ok)?
        .kappas()?;
    let mut printer = Printer::of(language, request.lowered);
    let (source, printed_from) = printer.module_with_provenance(program, entry, &name, label)?;
    let header = printer
        .interface(program, entry, &name, label)?
        .map_or_else(|| Err("the C module has no `interface` row".to_owned()), Ok)?;
    let source_path = format!("src/{}.c", request.name);
    let header_path = format!("include/{}.h", request.name);
    let recursive: Vec<usize> = core
        .functions
        .iter()
        .enumerate()
        .filter(|(_, f)| f.recursive)
        .map(|(at, _)| at)
        .collect();
    let mut files = serde_json::Map::new();
    files.insert(
        source_path.clone(),
        Kappa::of(source.as_bytes()).label().into(),
    );
    files.insert(
        header_path.clone(),
        Kappa::of(header.as_bytes()).label().into(),
    );
    let provenance = serde_json::json!({
        "spec": "lexlean/c-provenance/1",
        "name": request.name,
        "version": request.version,
        "target": TARGET,
        "certified": false,
        "program": label,
        "compiler_semantics": crate::compiler_semantics_id_for(crate::LANGUAGE_1_2).label(),
        "language": language.kappa().label(),
        "runtime": runtime.label(),
        "renderer": renderer.label(),
        "export": name,
        "exports": [{"name": request.export, "function": entry, "symbol": name}],
        "recursive_functions": recursive,
        "stack": "the C stack of the calling thread: the package sets and checks no limit, a self tail call is a loop, and each function in recursive_functions recurses in C, so exhausting the stack is the recursion effect's abort where the host guards its stack and is not detected where it does not",
        "flags": FLAGS,
        "files": files,
        "printed_from": printed_from,
    });
    let provenance = crate::artifact::canonical_ser::to_file_bytes(&provenance)
        .map_err(|error| format!("provenance: {error}"))?;
    Ok(vec![
        (source_path, source.into_bytes()),
        (header_path, header.into_bytes()),
        ("provenance.json".to_owned(), provenance),
    ])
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
        let Some((_, ty)) = function.parameters.first() else {
            continue;
        };
        let entry = captures
            .entry(key(ty))
            .or_insert_with(|| (ty.clone(), Vec::new()));
        for stmt in &function.body {
            if let imperative::Stmt::Switch { arms, .. } = stmt {
                for arm in arms {
                    if let imperative::ArmShape::Closure {
                        function: closed,
                        captured,
                    } = arm.shape
                    {
                        if let Some(callee) = core.functions.get(closed as usize) {
                            entry.1.extend(
                                callee
                                    .parameters
                                    .iter()
                                    .take(captured)
                                    .map(|(_, ty)| ty.clone()),
                            );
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
            Ty::Option { value } | Ty::List { element: value } => {
                holds(value, target, core, captures, seen)
            }
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                holds(a, target, core, captures, seen) || holds(b, target, core, captures, seen)
            }
            Ty::Adt { index } => core.adts.get(*index as usize).is_some_and(|adt| {
                adt.constructors
                    .iter()
                    .flatten()
                    .any(|field| holds(field, target, core, captures, seen))
            }),
            Ty::Fn { .. } => captures.get(&here).is_some_and(|(_, held)| {
                held.iter()
                    .any(|capture| holds(capture, target, core, captures, seen))
            }),
            Ty::Unit
            | Ty::Bool
            | Ty::Nat
            | Ty::Int
            | Ty::Fixed { .. }
            | Ty::String
            | Ty::Bytes
            | Ty::Ordering => false,
        }
    }
    captures.iter().find_map(|(target, (ty, held))| {
        let mut seen = BTreeSet::new();
        held.iter()
            .any(|capture| holds(capture, target, core, &captures, &mut seen))
            .then(|| ty.clone())
    })
}
