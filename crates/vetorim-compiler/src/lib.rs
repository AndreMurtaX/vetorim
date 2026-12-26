use vetorim_bytecode::{Instruction, Op, Program};
mod script;
pub use script::{
    HandlerLocation, LocatedController, compile_controller, compile_script, compile_with_locations,
    read_script,
};
pub const MAX_ACTIONS: usize = Program::LIMIT;
pub fn compile(source: &str) -> Result<Program, String> {
    let mut statements = source.split(';').enumerate().map(|(index, text)| {
        if index >= Program::LIMIT {
            return Err("maximum 16 instructions per click".to_string());
        }
        parse(text).map_err(|e| format!("instruction {}: {e}", index + 1))
    });
    let first = statements.next().ok_or("empty click program")??;
    Program::new(first, statements.collect::<Result<Vec<_>, _>>()?)
}
fn parse(source: &str) -> Result<Instruction, String> {
    let mut words = source.split_whitespace();
    let op = words.next().unwrap_or_default().parse::<Op>()?;
    let target = words.next().ok_or("missing target ID")?;
    if words.next().is_some() {
        return Err("use one action and one target per instruction".into());
    }
    Ok(Instruction {
        op,
        target: target.into(),
    })
}
/// Replace only target tokens, retaining the original spacing and separators.
pub fn rename_target(action: &str, old: &str, new: &str) -> Result<String, String> {
    if new.is_empty() || new.contains(';') || new.contains(char::is_whitespace) {
        return Err("Expected a single target token".into());
    }
    remap_targets(action, |target| (target == old).then_some(new))
}
/// Rewrite each original target once without changing command text or spacing.
pub fn remap_targets<'a>(
    action: &str,
    lookup: impl Fn(&str) -> Option<&'a str>,
) -> Result<String, String> {
    let program = compile(action)?;
    let mut result = String::with_capacity(action.len());
    for (index, (statement, (_, target))) in
        action.split(';').zip(program.instructions()).enumerate()
    {
        if index != 0 {
            result.push(';');
        }
        if let Some(new) = lookup(target) {
            if new.is_empty() || new.contains(';') || new.contains(char::is_whitespace) {
                return Err("Expected a single target token".into());
            }
            let end = statement.trim_end().len();
            result.push_str(&statement[..end - target.len()]);
            result.push_str(new);
            result.push_str(&statement[end..]);
        } else {
            result.push_str(statement);
        }
    }
    Ok(result)
}
#[test]
fn exact_target_tokens() {
    assert_eq!(
        rename_target(" play  play ;pause play2;\treset play\n", "play", "moon").unwrap(),
        " play  moon ;pause play2;\treset moon\n"
    );
    assert!(rename_target("play one", "one", "one;pause two").is_err());
    assert!(rename_target("play one two", "one", "moon").is_err());
}
/// Remap self-references when duplicating an object.
pub fn duplicate(action: &str, old: &str, new: &str) -> Result<String, String> {
    let program = compile(action)?;
    if !program.instructions().any(|(_, target)| target == old) {
        return Ok(action.into());
    }
    Ok(action
        .split(';')
        .zip(program.instructions())
        .map(|(text, (_, target))| {
            let command = text.split_whitespace().next().unwrap();
            format!("{command} {}", if target == old { new } else { target })
        })
        .collect::<Vec<_>>()
        .join("; "))
}
#[test]
fn reverse_targets() {
    let full = vec!["reverse a"; 16].join(";");
    assert_eq!(compile(&full).unwrap().instructions().count(), 16);
    assert!(compile(&format!("{full};reverse b")).is_err());
    assert_eq!(
        duplicate("reverse a;reverse ab", "a", "c").unwrap(),
        "reverse c; reverse ab"
    );
    assert_eq!(rename_target("reverse a", "a", "d").unwrap(), "reverse d");
    for bad in ["reverse", "reverse a b", "collect a;reverse a"] {
        assert!(compile(bad).is_err());
    }
}
#[test]
fn limits_and_duplication() {
    let full = vec!["toggle a"; 16].join(";");
    assert_eq!(compile(&full).unwrap().instructions().count(), 16);
    assert!(compile(&format!("{full};play a")).is_err());
    for bad in [
        "play a;",
        ";reset a",
        "play a;;pause b",
        "collect a; play b",
        "toggle b;collect a",
    ] {
        assert!(compile(bad).is_err());
    }
    assert_eq!(
        duplicate("reset a; toggle ab;play a", "a", "copy").unwrap(),
        "reset copy; toggle ab; play copy"
    );
}
#[test]
fn invalid() {
    for s in ["", "go a", "play", "pause a b"] {
        assert!(compile(s).is_err())
    }
}
