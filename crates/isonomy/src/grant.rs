//! Who is asking, where, and whether they may. Everything is pure: the same grants give the same answer.

use std::collections::{HashMap, HashSet};

use crate::action::{Effect, Nature};
use crate::registry::{Declared, Registry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Person,
    Agent,
    Service,
}

impl Kind {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Agent => "agent",
            Self::Service => "service",
        }
    }
}

/// One field of a place. "There is none" and "nobody told us" are two different things: on what is not known, a restriction holds back and nothing
/// opens, except a grant that holds everywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Field<T> {
    #[default]
    Unknown,
    /// Known to be nowhere: in no project, held by nobody.
    Nothing,
    Known(T),
}

impl<T> Field<T> {
    /// For a source where a missing value means "there is none".
    #[must_use]
    pub fn or_nothing(value: Option<T>) -> Self {
        value.map_or(Self::Nothing, Self::Known)
    }

    #[must_use]
    pub const fn known(&self) -> Option<&T> {
        if let Self::Known(value) = self { Some(value) } else { None }
    }
}

/// Where an action acts, or where an actor works. What is not said is `Unknown`, never guessed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Place {
    pub org: Field<String>,
    pub team: Field<String>,
    pub project: Field<String>,
    /// Who holds the thing aimed at.
    pub held_by: Field<HeldBy>,
}

/// A host that knows the key gives it; a host that knows only the name can only make answers stricter: "only its own" opens by the whole key,
/// and holds back by the name alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldBy {
    /// `Actor::key`.
    Key(String),
    Name(String),
}

impl HeldBy {
    fn name(&self) -> &str {
        match self {
            Self::Key(key) => key.rsplit(['/', ':']).next().unwrap_or(key),
            Self::Name(name) => name,
        }
    }
}

/// Why no actor was built: its name would let it pass for another one, in the table of grants or on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadName {
    Identity,
    Org,
    Project,
}

impl std::fmt::Display for BadName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let which = match self {
            Self::Identity => "identity",
            Self::Org => "organization",
            Self::Project => "project",
        };
        write!(f, "the {which} is empty, or holds \"/\", \":\", a control or invisible character, or a space at either end")
    }
}

impl std::error::Error for BadName {}

/// `:` and `/` separate the parts of a key: a name holding one could spell someone else's key.
/// One holding an invisible character would look like someone else.
fn sound_name(name: &str) -> bool {
    !name.is_empty() && name.trim() == name && !name.chars().any(|c| matches!(c, '/' | ':') || c.is_control() || deceives(c))
}

/// Characters that show nothing, or that turn the reading direction around.
fn deceives(c: char) -> bool {
    matches!(
        c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}'
            | '\u{fff0}'..='\u{fffb}' | '\u{13430}'..='\u{1343f}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    )
}

/// It does NOT deserialize, and its fields cannot be set from outside: only an entry gate builds one, from a session or a certificate.
#[derive(Debug, Clone)]
pub struct Actor {
    kind: Kind,
    identity: String,
    roles: Vec<String>,
    place: Place,
}

impl Actor {
    /// # Errors
    /// The identity, the organization or the project cannot be part of a key. A bad name is refused, never repaired: a repaired one could be someone else's.
    pub fn new(kind: Kind, identity: &str, roles: &[&str], place: Place) -> Result<Self, BadName> {
        if !sound_name(identity) {
            return Err(BadName::Identity);
        }
        if !place.org.known().is_none_or(|o| sound_name(o)) {
            return Err(BadName::Org);
        }
        if !place.project.known().is_none_or(|p| sound_name(p)) {
            return Err(BadName::Project);
        }
        Ok(Self { kind, identity: identity.to_owned(), roles: roles.iter().map(|&r| r.to_owned()).collect(), place })
    }

    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The name that signs. On a screen, show the kind and the project next to it: letters from two alphabets can look alike, and the same accent can
    /// be written in two ways, so two different names may read the same.
    #[must_use]
    pub fn identity(&self) -> &str {
        &self.identity
    }

    #[must_use]
    pub fn roles(&self) -> &[String] {
        &self.roles
    }

    #[must_use]
    pub const fn place(&self) -> &Place {
        &self.place
    }

    /// The name under which its grants and keys are filed: an agent and a person with the same name, or the same name in two projects or two
    /// organizations, are never confused. `Actor::new` refuses the names that would allow it.
    ///
    /// `kind:org/project/name`, with an empty project when there is only an organization; `kind:project/name` or `kind:name` without one. The gate
    /// must build an actor from the same facts every time: a grant set on the key that says the organization does not reach an actor built
    /// without it.
    #[must_use]
    pub fn key(&self) -> String {
        let (kind, name) = (self.kind.word(), &self.identity);
        match (self.place.org.known(), self.place.project.known()) {
            (Some(org), project) => format!("{kind}:{org}/{}/{name}", project.map_or("", String::as_str)),
            (None, Some(project)) => format!("{kind}:{project}/{name}"),
            (None, None) => format!("{kind}:{name}"),
        }
    }
}

/// On whose behalf the actor acts. The program that runs the agent sets it, never the model.
#[derive(Debug, Clone)]
pub enum OnBehalf {
    /// Never empty, and people only: `OnBehalf::people` sees to it.
    People(People),
    /// A mandate written by a person. As long as nothing keeps or checks mandates, it opens no more than a routine does.
    Mandate(String),
    /// A routine written by a person: the actor works by itself, and only the grants of its own post count, never `*`.
    /// Not for a person acting for themselves: that is `OnBehalf::themselves`.
    Itself,
    /// The request does not say, or names someone the gate does not know: always `No`.
    Unknown,
}

#[derive(Debug, Clone)]
pub struct People(Vec<Actor>);

impl OnBehalf {
    /// Those an agent acts for; for a person acting alone, see `themselves`. `None`: the list is empty, or holds something other than a person.
    #[must_use]
    pub fn people(who: Vec<Actor>) -> Option<Self> {
        (!who.is_empty() && who.iter().all(|a| a.kind == Kind::Person)).then_some(Self::People(People(who)))
    }

    /// A person acting for themselves, and not `Itself`: that one is a routine working alone, and a grant on `*` would open nothing to it.
    /// `None`: this is not a person.
    #[must_use]
    pub fn themselves(person: &Actor) -> Option<Self> {
        Self::people(vec![person.clone()])
    }

    #[must_use]
    pub fn named(&self) -> &[Actor] {
        if let Self::People(People(p)) = self { p } else { &[] }
    }
}

/// From the widest to the strictest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    Do,
    Ask,
    No,
}

impl Answer {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Do => "do",
            Self::Ask => "ask",
            Self::No => "no",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [Self::Do, Self::Ask, Self::No].into_iter().find(|a| a.word() == word)
    }
}

/// Why it is no.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Nothing is written: a person can open it.
    NothingWritten,
    /// Someone closed it.
    Closed,
    /// Answering in a person's place, or touching grants.
    PeopleOnly,
    /// The person it acts for does not have it.
    NotTheirs,
    /// Nobody knows on whose behalf it acts.
    UnknownBehalf,
}

impl Reason {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::NothingWritten => "nothing_written",
            Self::Closed => "closed",
            Self::PeopleOnly => "people_only",
            Self::NotTheirs => "not_theirs",
            Self::UnknownBehalf => "unknown_behalf",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Do,
    /// A person accepts first.
    Ask,
    No(Reason),
}

impl Decision {
    #[must_use]
    pub const fn answer(self) -> Answer {
        match self {
            Self::Do => Answer::Do,
            Self::Ask => Answer::Ask,
            Self::No(_) => Answer::No,
        }
    }

    #[must_use]
    pub fn strictest(self, other: Self) -> Self {
        if other.answer() > self.answer() { other } else { self }
    }
}

/// What a grant is about. The order is that of precision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// `*`
    Everything,
    /// `@read`: everything that changes nothing.
    Reads,
    /// `item.*`
    Family(String),
    /// `item.add`
    One(String),
}

/// As `What::parse` reads it.
impl std::fmt::Display for What {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Everything => f.write_str("*"),
            Self::Reads => f.write_str("@read"),
            Self::Family(object) => write!(f, "{object}.*"),
            Self::One(id) => f.write_str(id),
        }
    }
}

impl What {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let word = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        match text {
            "*" => return Some(Self::Everything),
            "@read" => return Some(Self::Reads),
            _ => {}
        }
        let (object, verb) = text.split_once('.').filter(|(o, _)| word(o))?;
        if verb == "*" { Some(Self::Family(object.to_owned())) } else { word(verb).then(|| Self::One(text.to_owned())) }
    }

    /// By the current name of the action. An exact name also covers it under its former names.
    #[must_use]
    pub fn covers(&self, d: &Declared) -> bool {
        match self {
            Self::Everything => true,
            Self::Reads => matches!(d.action.effect, Effect::Read),
            Self::Family(object) => d.action.id.split_once('.').is_some_and(|(o, _)| o == object),
            Self::One(id) => d.action.id == id || d.action.alias.contains(&id.as_str()),
        }
    }

    const fn precision(&self) -> u8 {
        match self {
            Self::Everything => 0,
            Self::Reads => 1,
            Self::Family(_) => 2,
            Self::One(_) => 3,
        }
    }

    /// "Whatever reads" and "the items" overlap without either containing the other: neither is more precise.
    const fn at_least_as_precise(&self, other: &Self) -> bool {
        !matches!((self, other), (Self::Reads, Self::Family(_)) | (Self::Family(_), Self::Reads)) && self.precision() >= other.precision()
    }

    /// It names no sort of thing: it opens nothing to an agent working by itself.
    const fn names_nothing(&self) -> bool {
        matches!(self, Self::Everything | Self::Reads)
    }

    const fn names_one_action(&self) -> bool {
        matches!(self, Self::One(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    /// `everywhere`
    Everywhere,
    /// `own_org`: the one where the actor works.
    OwnOrg,
    /// `org:<id>`
    Org(String),
    /// `team:<org>/<id>`
    Team(String, String),
    /// `own_project`: the project where the actor works.
    OwnProject,
    /// `project:<id>`
    Project(String),
}

impl Where {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let name = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        match text {
            "everywhere" => return Some(Self::Everywhere),
            "own_org" => return Some(Self::OwnOrg),
            "own_project" => return Some(Self::OwnProject),
            _ => {}
        }
        let (sort, id) = text.split_once(':')?;
        match sort {
            "org" => name(id).map(Self::Org),
            "project" => name(id).map(Self::Project),
            "team" => id.split_once('/').and_then(|(o, t)| Some(Self::Team(name(o)?, name(t)?))),
            _ => None,
        }
    }

    /// For certain: a place that is not known is inside no other.
    #[must_use]
    pub fn contains(&self, p: &Place, actor: &Actor) -> bool {
        self.locates(p, actor) == Some(true)
    }

    /// `None`: nobody knows.
    fn locates(&self, p: &Place, actor: &Actor) -> Option<bool> {
        let is = |a: &Field<String>, b: &str| match a {
            Field::Known(a) => Some(a == b),
            Field::Nothing => Some(false),
            Field::Unknown => None,
        };
        let same = |a: &Field<String>, b: &Field<String>| match b {
            Field::Known(b) => is(a, b),
            Field::Nothing => Some(false),
            Field::Unknown if *a == Field::Nothing => Some(false),
            Field::Unknown => None,
        };
        match self {
            Self::Everywhere => Some(true),
            Self::OwnOrg => same(&actor.place.org, &p.org),
            Self::Org(o) => is(&p.org, o),
            Self::Team(o, t) => match (is(&p.org, o), is(&p.team, t)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            },
            Self::OwnProject => same(&actor.place.project, &p.project),
            Self::Project(id) => is(&p.project, id),
        }
    }

    const fn precision(&self) -> u8 {
        match self {
            Self::Everywhere => 0,
            Self::OwnOrg | Self::Org(_) => 1,
            Self::Team(..) => 2,
            Self::OwnProject | Self::Project(_) => 3,
        }
    }
}

/// To whom a grant is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holder {
    Role(String),
    /// `Actor::key`.
    Actor(String),
}

/// Why no grant was made: what was written covers no action of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoversNothing {
    /// As it was written.
    pub written: String,
    /// The closest name that does cover something, if one is close enough to be what was meant.
    pub closest: Option<String>,
}

impl std::fmt::Display for CoversNothing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"{}\" covers no action", self.written)?;
        self.closest.as_ref().map_or(Ok(()), |name| write!(f, ", did you mean \"{name}\"?"))
    }
}

impl std::error::Error for CoversNothing {}

/// A family answers for a family, an action for an action: suggesting something wider would open or close more than was meant.
fn closest(registry: &Registry, what: &What) -> Option<String> {
    let family = |id: &str| id.split_once('.').map(|(object, _)| object.to_owned());
    let (written, known): (&str, Vec<(String, String)>) = match what {
        What::Everything | What::Reads => return None,
        What::One(id) => (id, registry.all().iter().map(|d| (d.action.id.to_owned(), d.action.id.to_owned())).collect()),
        // A family that every action has left is known by its former name, and leads to the present one.
        What::Family(object) => {
            let names = |d: &Declared| {
                let now = family(d.action.id)?;
                let all = std::iter::once(&d.action.id).chain(d.action.alias).filter_map(|name| family(name));
                Some(all.map(|name| (name, format!("{now}.*"))).collect::<Vec<_>>())
            };
            (object, registry.all().iter().filter_map(names).flatten().collect())
        }
    };
    let (far, name) = known.into_iter().map(|(name, meant)| (distance(written, &name), meant)).min()?;
    (far <= 1 + written.chars().count() / 4).then_some(name)
}

/// How many characters to add, remove or replace to go from one to the other.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.chars().count()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut next = vec![i + 1];
        for ((y, pair), left) in b.chars().zip(row.windows(2)).zip(0..) {
            let replaced = pair[0] + usize::from(x != y);
            next.push(replaced.min(pair[1] + 1).min(next[left] + 1));
        }
        row = next;
    }
    row.last().copied().unwrap_or_default()
}

/// Its fields cannot be set one by one: changed without its note, a grant would vouch for actions nobody has looked at.
#[derive(Debug, Clone)]
pub struct Grant {
    to: Holder,
    what: What,
    at: Where,
    own_only: bool,
    answer: Answer,
    seen: HashMap<String, String>,
}

impl Grant {
    /// A grant being set now. It notes every action it covers today, with its fingerprint, whatever the answer: a `do` then opens these actions as
    /// they are, and a restriction on `@read` can follow one that begins to write.
    ///
    /// Whoever sets it vouches for what it covers today: show them `Registry::covered` first. An action added later, or changed, is not in the note.
    ///
    /// # Errors
    /// It covers no action of this registry. A mistyped `no` would otherwise look like a closed door, and close nothing.
    ///
    /// Only the action is checked: the registry knows neither the places nor the holders, so check `at` and `to` against your own lists.
    pub fn new(registry: &Registry, to: Holder, what: What, at: Where, answer: Answer) -> Result<Self, CoversNothing> {
        let seen: HashMap<_, _> = registry.covered(&what).into_iter().map(|d| (d.action.id.to_owned(), d.fingerprint.clone())).collect();
        if seen.is_empty() {
            return Err(CoversNothing { closest: closest(registry, &what), written: what.to_string() });
        }
        Ok(Self { to, what, at, own_only: false, answer, seen })
    }

    /// The same grant, only on what the actor holds itself.
    #[must_use]
    pub fn only_its_own(mut self) -> Self {
        self.own_only = true;
        self
    }

    /// A grant read back from where it was stored, with the note it had: what `seen` gave when it was set. Never for a new one: an empty or
    /// recomputed note would lose what was reviewed, or vouch for what was not.
    ///
    /// It accepts an action that no longer exists: a stored `no` stays readable, and closes again if the action comes back.
    #[must_use]
    pub const fn from_stored(to: Holder, what: What, at: Where, own_only: bool, answer: Answer, seen: HashMap<String, String>) -> Self {
        Self { to, what, at, own_only, answer, seen }
    }

    #[must_use]
    pub const fn to(&self) -> &Holder {
        &self.to
    }

    #[must_use]
    pub const fn what(&self) -> &What {
        &self.what
    }

    #[must_use]
    pub const fn at(&self) -> &Where {
        &self.at
    }

    /// Only what the actor holds itself.
    #[must_use]
    pub const fn own_only(&self) -> bool {
        self.own_only
    }

    #[must_use]
    pub const fn answer(&self) -> Answer {
        self.answer
    }

    /// The actions this grant covered when it was set, each with its fingerprint at that time. To be stored with the rest.
    #[must_use]
    pub const fn seen(&self) -> &HashMap<String, String> {
        &self.seen
    }

    fn belongs_to(&self, actor: &Actor) -> bool {
        match &self.to {
            Holder::Role(r) => actor.roles.contains(r),
            Holder::Actor(key) => *key == actor.key(),
        }
    }

    fn applies_to(&self, actor: &Actor, d: &Declared, p: &Place) -> bool {
        let holds_back = self.answer != Answer::Do;
        let covered = self.what.covers(d) || (holds_back && self.used_to_cover(d));
        // Leaving out the place or the holder never opens more than giving it: a `do` whose note is out of date makes the agent ask again, it does
        // not vanish behind a wider grant already seen.
        let unsure = holds_back || !self.has_seen(d);
        let there = self.at.locates(p, actor).unwrap_or(unsure);
        let held = self.is_its_own(actor, p).unwrap_or(unsure);
        held && there && covered && self.belongs_to(actor)
    }

    /// `None`: nobody knows, or only the name is the same. A name that no actor could bear says nothing about who holds it.
    fn is_its_own(&self, actor: &Actor, p: &Place) -> Option<bool> {
        match &p.held_by {
            _ if !self.own_only => Some(true),
            Field::Known(HeldBy::Key(key)) if *key == actor.key() => Some(true),
            Field::Known(h) if sound_name(h.name()) && h.name() != actor.identity() => Some(false),
            Field::Nothing => Some(false),
            Field::Known(_) | Field::Unknown => None,
        }
    }

    /// A family the action has left, one of its former names being still in it; or the reads, when this grant has seen it before it began to write.
    fn used_to_cover(&self, d: &Declared) -> bool {
        let mut former = d.action.alias.iter();
        match &self.what {
            What::Family(object) => former.any(|name| name.split_once('.').is_some_and(|(o, _)| o == object)),
            What::Reads => self.seen.contains_key(d.action.id) || former.any(|name| self.seen.contains_key(*name)),
            What::Everything | What::One(_) => false,
        }
    }

    /// By the current name, in a place known for certain, held by the whole key. A grant that applies without this holds back and opens nothing.
    fn opens(&self, actor: &Actor, d: &Declared, p: &Place) -> bool {
        self.what.covers(d) && self.at.contains(p, actor) && self.is_its_own(actor, p) == Some(true)
    }

    /// One rank per axis. "Only its own" narrows the place without comparing to other places: so it has a rank of its own.
    fn precisions(&self) -> [u8; 4] {
        [u8::from(matches!(self.to, Holder::Actor(_))), self.what.precision(), self.at.precision(), u8::from(self.own_only)]
    }

    /// At least as precise on every axis, and more precise on one.
    fn prevails_over(&self, other: &Self) -> bool {
        let (a, b) = (self.precisions(), other.precisions());
        a != b && self.what.at_least_as_precise(&other.what) && a.iter().zip(&b).all(|(a, b)| a >= b)
    }

    fn has_seen(&self, d: &Declared) -> bool {
        self.seen.get(d.action.id) == Some(&d.fingerprint)
    }
}

/// What holds an agent back even when a grant is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Caution {
    /// An action that is new, or has changed since the grant was set.
    New,
    Rule,
    Send,
    Erase,
    Pay,
    Access,
    Key,
}

impl Caution {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Rule => "rule",
            Self::Send => "send",
            Self::Erase => "erase",
            Self::Pay => "pay",
            Self::Access => "access",
            Self::Key => "key",
        }
    }

    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        [Self::New, Self::Rule, Self::Send, Self::Erase, Self::Pay, Self::Access, Self::Key].into_iter().find(|c| c.word() == word)
    }

    const fn of(n: Nature) -> Option<Self> {
        match n {
            Nature::Send => Some(Self::Send),
            Nature::Erase => Some(Self::Erase),
            Nature::Pay => Some(Self::Pay),
            Nature::Access => Some(Self::Access),
            Nature::Key => Some(Self::Key),
            Nature::Rule => Some(Self::Rule),
            // Closed before any caution comes into play.
            Nature::Decide | Nature::Govern => None,
        }
    }
}

/// By default: every caution is on, and nobody knows whether text from outside is in the conversation.
#[derive(Debug, Clone, Default)]
pub struct Circumstances {
    /// The cautions a person has switched off.
    pub switched_off: HashSet<Caution>,
    pub outside_text: Option<bool>,
    /// The creations a person has just refused to this actor: for it, a `do` grant on them comes down to `ask`.
    pub refused: HashSet<String>,
}

impl Circumstances {
    /// Under any of its names: a renamed action does not lose its No.
    fn was_just_refused(&self, d: &Declared) -> bool {
        std::iter::once(&d.action.id).chain(d.action.alias).any(|name| self.refused.contains(*name))
    }

    fn holds_back(&self, d: &Declared, seen: bool) -> bool {
        let on = |c| !self.switched_off.contains(&c);
        let nature = |n: &Nature| Caution::of(*n).is_some_and(|c| on(c) && (c == Caution::Rule || self.outside_text != Some(false)));
        (!seen && on(Caution::New)) || d.action.natures.iter().any(nature)
    }
}

/// `alone`: it works by itself.
fn for_one(actor: &Actor, alone: bool, d: &Declared, p: &Place, grants: &[Grant], c: &Circumstances) -> Decision {
    let own: Vec<&Grant> = grants.iter().filter(|g| g.applies_to(actor, d, p)).collect();
    // Before setting anything aside: a `no` set on everything also closes an actor working by itself.
    if own.iter().any(|g| g.answer == Answer::No) {
        return Decision::No(Reason::Closed);
    }
    // Answering a request and changing a grant are given by name: "everything" does not contain them.
    let by_name_only = d.action.natures.iter().any(|n| matches!(n, Nature::Decide | Nature::Govern));
    let too_broad = |g: &Grant| (alone && g.what.names_nothing()) || (by_name_only && !g.what.names_one_action());
    let only_holds_back = |g: &Grant| !g.opens(actor, d, p);
    // A grant set on everything opens nothing to an actor working by itself, but it does hold it back: setting it aside when it says `ask` too
    // would let an agent dodge the request by claiming a routine. Holding back is not opening: on its own, it gives nothing.
    let counting: Vec<&Grant> = own.into_iter().filter(|g| !(too_broad(g) && g.answer == Answer::Do)).collect();
    if counting.iter().all(|g| too_broad(g) || only_holds_back(g)) {
        return Decision::No(Reason::NothingWritten);
    }
    // A `do` that only holds back sets no stricter grant aside.
    let sets_aside = |other: &Grant, g: &Grant| other.prevails_over(g) && !(other.answer == Answer::Do && only_holds_back(other));
    let left: Vec<&Grant> = counting.iter().filter(|g| !counting.iter().any(|other| sets_aside(other, g))).copied().collect();
    match left.iter().map(|g| g.answer).max() {
        None | Some(Answer::No) => Decision::No(Reason::NothingWritten),
        Some(Answer::Ask) => Decision::Ask,
        Some(Answer::Do) if actor.kind != Kind::Person && c.holds_back(d, left.iter().all(|g| g.has_seen(d))) => Decision::Ask,
        Some(Answer::Do) => Decision::Do,
    }
}

/// The only rule. `grants`: those of the actor and of the people it acts for, together; what is not written there is `No`.
///
/// The same table is read for the actor and for each person it acts for, and the strictest answer wins: nobody obtains through an agent what
/// they could not do themselves.
#[must_use]
pub fn decide(actor: &Actor, behalf: &OnBehalf, d: &Declared, p: &Place, grants: &[Grant], c: &Circumstances) -> Decision {
    if actor.kind != Kind::Person && d.action.natures.iter().any(|n| matches!(n, Nature::Decide | Nature::Govern)) {
        return Decision::No(Reason::PeopleOnly);
    }
    let its_own = for_one(actor, matches!(behalf, OnBehalf::Itself | OnBehalf::Mandate(_)), d, p, grants, c);
    let of_others = match behalf {
        OnBehalf::Itself | OnBehalf::Mandate(_) => Decision::Do,
        OnBehalf::Unknown => return Decision::No(Reason::UnknownBehalf),
        OnBehalf::People(People(people)) => {
            let theirs = people.iter().map(|q| for_one(q, false, d, p, grants, c)).fold(Decision::Do, Decision::strictest);
            if matches!(theirs, Decision::No(_)) { Decision::No(Reason::NotTheirs) } else { theirs }
        }
    };
    let said = its_own.strictest(of_others);
    // Nothing exists yet to attach this No to: rather than look for something similar, the person sees the request again.
    let look_again = actor.kind != Kind::Person && c.was_just_refused(d);
    if look_again { said.strictest(Decision::Ask) } else { said }
}
