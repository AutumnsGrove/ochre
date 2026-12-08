//! The prompt string for one step.
//!
//! Milestone 0 has no model to read it, so what matters is that it is built the same way every
//! time from the same inputs: its hash goes in the log (`prompt_hash`), and that hash is how
//! someone can later say what the painter was shown without us storing every prompt.

use std::fmt::Write;

pub struct PromptInput<'a> {
    pub persona: &'a str,
    pub brief_hash: &'a str,
    pub palette_name: &'a str,
    pub palette_version: u32,
    pub canvas_width: u32,
    pub canvas_height: u32,
    pub canvas_hash: &'a str,
    pub step: u32,
    pub max_steps: u32,
    /// Notes drained for this step, oldest first, as `(id, text)`.
    pub notes: &'a [(u64, &'a str)],
    /// Check ids that failed the last time the gate ran.
    pub failures: &'a [String],
}

pub fn build(input: &PromptInput<'_>) -> String {
    let mut out = String::new();
    // `write!` into a `String` cannot fail, so the `Result` is ignored. Anything that wrote to
    // a file here would have to handle it.
    let _ = writeln!(out, "persona: {}", input.persona);
    let _ = writeln!(out, "brief: {}", input.brief_hash);
    let _ = writeln!(
        out,
        "palette: {} v{}",
        input.palette_name, input.palette_version
    );
    let _ = writeln!(
        out,
        "canvas: {}x{} {}",
        input.canvas_width, input.canvas_height, input.canvas_hash
    );
    let _ = writeln!(out, "step: {} of {}", input.step, input.max_steps);
    if input.failures.is_empty() {
        let _ = writeln!(out, "gate: no failures on the last run");
    } else {
        let _ = writeln!(out, "gate: failing {}", input.failures.join(", "));
    }
    for (id, text) in input.notes {
        let _ = writeln!(out, "note {id}: {text}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<'a>(notes: &'a [(u64, &'a str)], failures: &'a [String]) -> PromptInput<'a> {
        PromptInput {
            persona: "scripted",
            brief_hash: "bh",
            palette_name: "p",
            palette_version: 2,
            canvas_width: 16,
            canvas_height: 16,
            canvas_hash: "ch",
            step: 3,
            max_steps: 10,
            notes,
            failures,
        }
    }

    #[test]
    fn same_inputs_same_prompt() {
        assert_eq!(build(&input(&[], &[])), build(&input(&[], &[])));
    }

    #[test]
    fn notes_and_failures_appear_in_the_prompt() {
        let failures = vec!["C1".to_string()];
        let prompt = build(&input(&[(7, "wider handle")], &failures));
        assert!(prompt.contains("note 7: wider handle"));
        assert!(prompt.contains("failing C1"));
    }
}
