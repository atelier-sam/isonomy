//! An agent acting for people never gets a wider answer than any of them would get alone: checked on tables of grants drawn at random.
//!
//! An actor working by itself (`OnBehalf::Itself`) has nobody to be compared with, and is not part of this promise.

use std::collections::HashMap;

use isonomy::{
    Action, Actor, Answer, Caution, Circumstances, Effect, Field, Grant, HeldBy, Holder, Kind, Nature, OnBehalf, Place, Registry, Target,
    Undo, What, Where, decide,
};
use serde_json::json;

const fn action(id: &'static str, effect: Effect, natures: &'static [Nature]) -> Action {
    Action {
        id,
        alias: &[],
        says: &[("en", "Act")],
        input: || json!({ "type": "object" }),
        output: || json!({}),
        effect,
        natures,
        version: 1,
    }
}
const CHANGE: Effect = Effect::Change { target: Target::New("item"), undo: Undo::Never("nothing removes it") };

static ACTIONS: [Action; 5] = [
    action("list.read", Effect::Read, &[]),
    action("list.add", CHANGE, &[]),
    action("list.send", CHANGE, &[Nature::Send]),
    action("list.close", CHANGE, &[Nature::Erase, Nature::Rule]),
    action("list.share", CHANGE, &[Nature::Govern]),
];

#[test]
fn an_agent_never_gets_more_than_its_person() {
    let registry = Registry::new(&ACTIONS).unwrap();
    let known = |s: &str| Field::Known(s.to_owned());
    let place = |project: &str| Place { org: known("o"), team: known("t"), project: known(project), held_by: Field::Unknown };
    let ann = Actor::new(Kind::Person, "ann", &["r"], place("home")).unwrap();
    let bob = Actor::new(Kind::Person, "bob", &["s"], place("away")).unwrap();
    let agent = Actor::new(Kind::Agent, "helper", &["r"], place("home")).unwrap();
    let service = Actor::new(Kind::Service, "mailer", &["s"], place("away")).unwrap();

    let mut state = 0x2026_1229_u64;
    let mut draw = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % n as u64).unwrap()
    };
    let mut answers = [0_u32; 3];
    let mut held_by_the_person = 0_u32;
    for _ in 0..300_000 {
        let d = &registry.all()[draw(ACTIONS.len())];
        let grants: Vec<Grant> = (0..5)
            .map(|_| {
                let to = match draw(6) {
                    0 => Holder::Role("r".into()),
                    1 => Holder::Role("s".into()),
                    n => Holder::Actor([&ann, &bob, &agent, &service][n - 2].key()),
                };
                let what = match draw(5) {
                    0 | 1 => What::parse("*"),
                    2 => What::parse("@read"),
                    3 => What::parse("list.*"),
                    _ => What::parse(d.action.id),
                };
                let at = ["everywhere", "org:o", "own_org", "own_project", "project:home", "project:away"][draw(6)];
                let answer = [Answer::Do, Answer::Do, Answer::Do, Answer::Ask, Answer::No][draw(5)];
                let seen: HashMap<String, String> =
                    if draw(3) == 0 { HashMap::new() } else { [(d.action.id.to_owned(), d.fingerprint.clone())].into() };
                Grant::from_stored(to, what.unwrap(), Where::parse(at).unwrap(), draw(5) == 0, answer, seen)
            })
            .collect();
        let c = Circumstances {
            switched_off: [Caution::New, Caution::Send, Caution::Erase, Caution::Rule].into_iter().filter(|_| draw(2) == 0).collect(),
            outside_text: [None, Some(false), Some(true)][draw(3)],
            refused: if draw(8) == 0 { [d.action.id.to_owned()].into() } else { [].into() },
        };
        let holders = [HeldBy::Key(ann.key()), HeldBy::Key(agent.key()), HeldBy::Name("helper".into())];
        let p = Place {
            org: [Field::Unknown, known("o"), known("o")][draw(3)].clone(),
            team: [Field::Nothing, known("t")][draw(2)].clone(),
            project: [Field::Unknown, known("home"), known("away")][draw(3)].clone(),
            held_by: Field::or_nothing(holders.get(draw(4)).cloned()),
        };

        let actor = [&agent, &service][draw(2)];
        let people = [vec![ann.clone()], vec![bob.clone()], vec![ann.clone(), bob.clone()]][draw(3)].clone();
        let through = decide(actor, &OnBehalf::people(people.clone()).unwrap(), d, &p, &grants, &c);
        answers[through.answer() as usize] += 1;
        for person in &people {
            let alone = decide(person, &OnBehalf::themselves(person).unwrap(), d, &p, &grants, &c);
            assert!(through.answer() >= alone.answer(), "{}: {through:?} for {people:?}, {alone:?} alone, {grants:?}", d.action.id);
        }
        // Would the actor have had more with nobody to answer to? Then it is the person who held it back.
        let widest = OnBehalf::people(vec![Actor::new(Kind::Person, "root", &["root"], place("home")).unwrap()]).unwrap();
        let mut open = grants.clone();
        open.extend(["*", d.action.id].map(|w| {
            Grant::from_stored(
                Holder::Role("root".into()),
                What::parse(w).unwrap(),
                Where::parse("everywhere").unwrap(),
                false,
                Answer::Do,
                HashMap::new(),
            )
        }));
        held_by_the_person += u32::from(decide(actor, &widest, d, &p, &open, &c).answer() < through.answer());
    }
    // The draw is worth something only if it gives every answer, and if the person is often the one who holds the agent back.
    assert!(answers.iter().all(|n| *n > 3_000) && held_by_the_person > 10_000, "{answers:?}, {held_by_the_person}");
}
