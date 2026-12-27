//! Ready-made grants, which are data. A profile is set on a role, then edited in the table like any other grant.
//!
//! Here, the ones that hold everywhere. A profile that names actions is written where those actions are declared.

use crate::grant::Answer;

#[derive(Debug, Clone, Copy)]
pub struct ProfileLine {
    /// As in `What::parse`.
    pub what: &'static str,
    /// As in `Where::parse`.
    pub at: &'static str,
    /// Only what the actor holds itself.
    pub own_only: bool,
    pub answer: Answer,
}

#[derive(Debug, Clone, Copy)]
pub struct Profile {
    /// The name of the role.
    pub id: &'static str,
    pub name: &'static str,
    pub lines: &'static [ProfileLine],
}

pub const EVERYTHING: Profile = Profile {
    id: "everything",
    name: "Everything",
    lines: &[ProfileLine { what: "*", at: "everywhere", own_only: false, answer: Answer::Do }],
};

pub const READ_ONLY: Profile = Profile {
    id: "read_only",
    name: "Read only",
    lines: &[ProfileLine { what: "@read", at: "everywhere", own_only: false, answer: Answer::Do }],
};
