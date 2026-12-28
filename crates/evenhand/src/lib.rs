//! ACTIONS (what can be done, written once in the code), ACTORS (a person, an agent, a service) and GRANTS (data).
//!
//! No action ever says "if this is an agent": the button a person clicks and the tool an agent calls are the same action, judged against the
//! same table of grants.
//!
//! Nothing here reads a database or opens a connection: the program using it brings its grants and builds the actors at its own gate.

mod action;
mod grant;
mod profiles;
mod registry;
mod schema;

pub use action::{Action, Effect, Nature, Target, Undo};
pub use grant::{
    Actor, Answer, BadName, Caution, Circumstances, CoversNothing, Decision, Field, Grant, HeldBy, Holder, Kind, OnBehalf, Place, Reason,
    What, Where, decide,
};
pub use profiles::{EVERYTHING, Profile, ProfileLine, READ_ONLY};
pub use registry::{Allowed, Declared, Registry};
pub use schema::{OrNull, input_schema, output_schema, restrict};

/// The version of the contract this code keeps, announced to whoever asks for the list of actions.
pub const CONTRACT: u32 = 1;
