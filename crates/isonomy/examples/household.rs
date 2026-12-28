//! A household, its assistant, and one table of grants. Prints what each of them may do.
//!
//! cargo run --example household

use std::error::Error;

use isonomy::{Action, Actor, Answer, Circumstances, Decision, Effect, Field, Grant, Holder, Kind, Nature, OnBehalf, Place, Registry};
use isonomy::{Target, Undo, What, Where, input_schema, output_schema};

#[derive(schemars::JsonSchema)]
struct Input {
    #[allow(dead_code, reason = "only its shape matters here")]
    text: String,
}

const fn change(id: &'static str, says: &'static [(&'static str, &'static str)], natures: &'static [Nature]) -> Action {
    let effect = Effect::Change { target: Target::New("entry"), undo: Undo::Never("kept short for the example") };
    Action { id, alias: &[], says, input: input_schema::<Input>, output: output_schema::<()>, effect, natures, version: 1 }
}

static READ: Action = Action { effect: Effect::Read, ..change("list.read", &[("en", "Read the shopping list")], &[]) };
static ADD: Action = change("item.add", &[("en", "Add to the shopping list")], &[]);
static WRITE: Action = change("message.send", &[("en", "Write to the neighbours")], &[Nature::Send]);
static PAY: Action = change("bill.pay", &[("en", "Pay a bill")], &[Nature::Pay]);
static GRANT: Action = change("grant.change", &[("en", "Change who may do what")], &[Nature::Govern]);

fn main() -> Result<(), Box<dyn Error>> {
    let registry = Registry::new([&READ, &ADD, &WRITE, &PAY, &GRANT])?;
    let home = Place { project: Field::Known("home".into()), ..Place::default() };
    let alma = Actor::new(Kind::Person, "alma", &["household"], home.clone())?;
    let helper = Actor::new(Kind::Agent, "helper", &["household"], home)?;

    // The whole table. The same two lines for the person and for the agent.
    let role = || Holder::Role("household".into());
    let grant = |what: &str| {
        Grant::new(&registry, role(), What::parse(what).ok_or("bad grant")?, Where::OwnProject, Answer::Do).map_err(Box::<dyn Error>::from)
    };
    let grants = [grant("*")?, grant("grant.change")?];

    let for_alma = OnBehalf::people(vec![alma.clone()]).ok_or("not a person")?;
    let calm = Circumstances { outside_text: Some(false), ..Circumstances::default() };
    let read_a_page = Circumstances { outside_text: Some(true), ..Circumstances::default() };

    let columns = [
        ("alma", registry.allowed(&alma, &for_alma, &grants, &calm)),
        ("helper, for alma", registry.allowed(&helper, &for_alma, &grants, &calm)),
        ("...after a web page", registry.allowed(&helper, &for_alma, &grants, &read_a_page)),
        ("...for nobody known", registry.allowed(&helper, &OnBehalf::Unknown, &grants, &calm)),
    ];
    print!("{:<26}", "");
    columns.iter().for_each(|(who, _)| print!("{who:<21}"));
    println!();
    for (row, declared) in registry.all().iter().enumerate() {
        print!("{:<26}", declared.action.says[0].1);
        columns.iter().for_each(|(_, may)| print!("{:<21}", word(may[row].decision)));
        println!();
    }
    Ok(())
}

const fn word(decision: Decision) -> &'static str {
    decision.answer().word()
}
