//! All the actions of a program, checked once at startup.

use std::collections::HashMap;
use std::fmt::Write as _;

use serde_json::{Map, Value, json};

use crate::action::{Action, Effect, Nature, Undo};
use crate::grant::{Actor, Circumstances, Decision, Field, Grant, HeldBy, OnBehalf, Place, What, decide};

/// An action of the registry, with what is computed once.
#[derive(Debug)]
pub struct Declared {
    pub action: &'static Action,
    pub input: Value,
    pub output: Value,
    /// Of the input, the effect, the natures, the version and what undoes it: what, once changed, calls for a person to look again.
    ///
    /// Not of the output, the target or the sentences: a program may word or show the same action differently. An author who makes an action give
    /// out more must raise its version.
    pub fingerprint: String,
}

/// What an actor may do with an action, in the place where it works.
#[derive(Debug)]
pub struct Allowed<'a> {
    pub declared: &'a Declared,
    /// On what it holds itself.
    pub decision: Decision,
    /// On what someone else holds, when that differs.
    pub on_others: Option<Decision>,
}

#[derive(Debug)]
pub struct Registry {
    all: Vec<Declared>,
    by_name: HashMap<&'static str, usize>,
}

/// Without the words that explain: fixing a comment does not close an action. `names`: the keys are field names, not words of the schema.
fn without_comments(v: &Value, names: bool) -> Value {
    match v {
        Value::Object(o) => {
            let keep = |key: &str| names || !matches!(key, "description" | "title" | "$schema" | "examples");
            let next = |key: &str| !names && matches!(key, "properties" | "$defs" | "patternProperties");
            let clean: Map<String, Value> =
                o.iter().filter(|(k, _)| keep(k)).map(|(k, v)| (k.clone(), without_comments(v, next(k)))).collect();
            Value::Object(clean)
        }
        Value::Array(l) => Value::Array(l.iter().map(|v| without_comments(v, false)).collect()),
        other => other.clone(),
    }
}

fn fingerprint(action: &Action, input: &Value) -> String {
    let mut natures: Vec<&str> = action.natures.iter().map(|n| n.word()).collect();
    natures.sort_unstable();
    // Why nothing undoes it is an explanation, like a comment.
    let undo = match action.effect {
        Effect::Read => json!(null),
        Effect::Change { undo: Undo::By(other), .. } => json!(["by", other]),
        Effect::Change { undo: Undo::Never(_), .. } => json!(["never"]),
    };
    let card = json!([without_comments(input, false), action.effect.word(), natures, action.version, undo]).to_string();
    let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, card.as_bytes());
    digest.as_ref().iter().fold(String::new(), |mut s, b| {
        // Writing into a string does not fail.
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn valid_name(id: &str) -> bool {
    let word = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    id.split_once('.').is_some_and(|(object, verb)| word(object) && word(verb))
}

impl Registry {
    /// # Errors
    /// Two actions with the same name, a malformed name, an empty sentence, a shape that is not one, a reading that claims to do more than use a
    /// key, an "undo" that does not exist.
    pub fn new(actions: impl IntoIterator<Item = &'static Action>) -> Result<Self, String> {
        let (mut all, mut by_name) = (Vec::new(), HashMap::new());
        for action in actions {
            for name in std::iter::once(&action.id).chain(action.alias) {
                if !valid_name(name) {
                    return Err(format!("action \"{name}\": a name is written \"object.verb\""));
                }
                if by_name.insert(*name, all.len()).is_some() {
                    return Err(format!("action \"{name}\": declared twice"));
                }
            }
            if action.says.is_empty() || action.says.iter().any(|(language, sentence)| language.is_empty() || sentence.is_empty()) {
                return Err(format!("action \"{}\": has no sentence", action.id));
            }
            // Such an action would open to whoever may read everything.
            if matches!(action.effect, Effect::Read)
                && let Some(n) = action.natures.iter().find(|n| **n != Nature::Key)
            {
                return Err(format!("action \"{}\": it only reads, so it cannot be \"{}\"", action.id, n.word()));
            }
            let (input, output) = ((action.input)(), (action.output)());
            if input["type"] != "object" || !output.is_object() {
                return Err(format!("action \"{}\": its input or its output has no shape", action.id));
            }
            all.push(Declared { action, fingerprint: fingerprint(action, &input), input, output });
        }
        for d in &all {
            if let Effect::Change { undo: Undo::By(other), .. } = d.action.effect
                && !by_name.contains_key(other)
            {
                return Err(format!("action \"{}\": \"{other}\", which undoes it, does not exist", d.action.id));
            }
        }
        Ok(Self { all, by_name })
    }

    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Declared> {
        self.by_name.get(name).and_then(|rank| self.all.get(*rank))
    }

    #[must_use]
    pub fn all(&self) -> &[Declared] {
        &self.all
    }

    /// The actions this covers today, to be shown to whoever is about to set a grant on it. `Grant::new` notes these and refuses an empty list.
    #[must_use]
    pub fn covered(&self, what: &What) -> Vec<&Declared> {
        self.all.iter().filter(|d| what.covers(d)).collect()
    }

    /// What this actor may do where it works, refusals included: this is what both the screen and the agent read.
    #[must_use]
    pub fn allowed(&self, actor: &Actor, behalf: &OnBehalf, grants: &[Grant], c: &Circumstances) -> Vec<Allowed<'_>> {
        let its_own = Place { held_by: Field::Known(HeldBy::Key(actor.key())), ..actor.place().clone() };
        let someone_elses = Place { held_by: Field::Nothing, ..its_own.clone() };
        let one = |declared| {
            let decision = decide(actor, behalf, declared, &its_own, grants, c);
            let other = decide(actor, behalf, declared, &someone_elses, grants, c);
            Allowed { declared, decision, on_others: (other != decision).then_some(other) }
        };
        self.all.iter().map(one).collect()
    }
}
