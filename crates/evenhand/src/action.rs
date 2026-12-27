//! What an action declares. No field has a default value: forgetting one does not compile.

use serde_json::Value;

/// What the action DOES, beyond writing. Its author describes it; the author does not decide who may use it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nature {
    /// Something goes out.
    Send,
    Erase,
    Pay,
    /// Share with a named person.
    Access,
    /// Make use of a key.
    Key,
    /// Change a working rule.
    Rule,
    /// Answer someone else's request. In this version, for people only: any other actor is refused, whatever its grants.
    Decide,
    /// Change a grant or a protection, create or replace a key. In this version, for people only, like `Decide`.
    Govern,
}

impl Nature {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Send => "send",
            Self::Erase => "erase",
            Self::Pay => "pay",
            Self::Access => "access",
            Self::Key => "key",
            Self::Rule => "rule",
            Self::Decide => "decide",
            Self::Govern => "govern",
        }
    }
}

/// What is shown when asking for approval.
#[derive(Debug, Clone, Copy)]
pub enum Target {
    /// Nothing exists yet: the input itself is shown.
    New(&'static str),
    /// A record already there: its sort, the input field that names it, and the one that gives the version the caller believed it saw, if any.
    Record { sort: &'static str, field: &'static str, version: Option<&'static str> },
}

#[derive(Debug, Clone, Copy)]
pub enum Undo {
    /// The action that undoes this one. The registry refuses a name it does not know.
    By(&'static str),
    /// Nothing undoes it: why.
    Never(&'static str),
}

/// Changing without saying what, or how to undo it, cannot be written.
#[derive(Debug, Clone, Copy)]
pub enum Effect {
    Read,
    Change { target: Target, undo: Undo },
}

impl Effect {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Change { .. } => "change",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Action {
    /// `object.verb`. Never changes: when renamed, the old name moves to `alias`.
    pub id: &'static str,
    pub alias: &'static [&'static str],
    /// The sentence on the button and in the journal, by language.
    pub says: &'static [(&'static str, &'static str)],
    pub input: fn() -> Value,
    pub output: fn() -> Value,
    pub effect: Effect,
    /// An action that only reads may carry nothing but `Key`.
    pub natures: &'static [Nature],
    /// Goes up when the meaning, the effect or what the output gives away changes: the fingerprint takes the version, and cannot see these alone.
    pub version: u32,
}

impl Action {
    /// Saying yes to it requires proof that a person is present, such as a face or a fingerprint. Every nature counts: an action that has none
    /// only writes inside the program, and can be undone.
    #[must_use]
    pub const fn needs_presence(&self) -> bool {
        !self.natures.is_empty()
    }
}
