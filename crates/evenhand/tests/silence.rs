//! Leaving out where something is, or who holds it, never opens more than saying it: checked on tables of grants drawn at random.

use std::collections::HashMap;

use evenhand::{
    Action, Actor, Answer, Caution, Circumstances, Effect, Field, Grant, HeldBy, Holder, Kind, OnBehalf, Place, Registry, Target, Undo,
    What, Where, decide,
};
use serde_json::json;

static ADD: Action = Action {
    id: "list.add",
    alias: &["item.add"],
    says: &[("en", "Add")],
    input: || json!({ "type": "object" }),
    output: || json!({}),
    effect: Effect::Change { target: Target::New("item"), undo: Undo::Never("nothing removes it") },
    natures: &[],
    version: 1,
};

#[test]
fn silence_never_opens_more() {
    let registry = Registry::new([&ADD]).unwrap();
    let add = registry.find("list.add").unwrap();
    let known = |s: &str| Field::Known(s.to_owned());
    let home = Place { org: known("o"), team: known("t"), project: known("home"), held_by: Field::Unknown };
    let person = Actor::new(Kind::Person, "helper", &["r"], home.clone()).unwrap();
    let agent = Actor::new(Kind::Agent, "helper", &["r"], home).unwrap();

    let mut state = 0x2026_1228_u64;
    let mut draw = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % n as u64).unwrap()
    };
    let mut answers = [0_u32; 3];
    for _ in 0..300_000 {
        let grants: Vec<Grant> = (0..4)
            .map(|_| {
                let to = [Holder::Role("r".into()), Holder::Actor(agent.key()), Holder::Actor(person.key())][draw(3)].clone();
                let what = What::parse(["*", "@read", "item.*", "list.*", "item.add"][draw(5)]).unwrap();
                let at = ["everywhere", "org:o", "own_org", "team:o/t", "own_project", "project:home", "project:x"][draw(7)];
                let answer = [Answer::Do, Answer::Do, Answer::Do, Answer::Ask, Answer::No][draw(5)];
                // Up to date, out of date, or never noted.
                let seen: HashMap<String, String> = match draw(4) {
                    0 | 1 => [("list.add".to_owned(), add.fingerprint.clone())].into(),
                    2 => [("list.add".to_owned(), "old".to_owned())].into(),
                    _ => HashMap::new(),
                };
                Grant::from_stored(to, what, Where::parse(at).unwrap(), draw(3) == 0, answer, seen)
            })
            .collect();
        let who = [&agent, &person][draw(2)];
        let behalf = if draw(3) == 0 { OnBehalf::Itself } else { OnBehalf::people(vec![person.clone()]).unwrap() };
        let switched_off = if draw(2) == 0 { [Caution::New].into() } else { [].into() };
        let c = Circumstances { switched_off, outside_text: Some(false), ..Circumstances::default() };

        let holders = [HeldBy::Key(who.key()), HeldBy::Key("agent:o/home/other".into()), HeldBy::Name("helper".into())];
        let said = Place {
            org: [Field::Nothing, known("o"), known("x")][draw(3)].clone(),
            team: [Field::Nothing, known("t"), known("x")][draw(3)].clone(),
            project: [Field::Nothing, known("home"), known("x")][draw(3)].clone(),
            held_by: Field::or_nothing(holders.get(draw(4)).cloned()),
        };
        let mut silent = said.clone();
        match draw(5) {
            0 => silent.org = Field::Unknown,
            1 => silent.team = Field::Unknown,
            2 => silent.project = Field::Unknown,
            3 => silent.held_by = Field::Unknown,
            _ => silent = Place::default(),
        }
        let when_said = decide(who, &behalf, add, &said, &grants, &c);
        let when_silent = decide(who, &behalf, add, &silent, &grants, &c);
        answers[when_said.answer() as usize] += 1;
        assert!(when_silent.answer() >= when_said.answer(), "{said:?} {when_said:?}, {silent:?} {when_silent:?}, {grants:?}");
    }
    // The draw is worth something only if it gives every answer.
    assert!(answers.iter().all(|n| *n > 10_000), "{answers:?}");
}
