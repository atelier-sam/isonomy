use evenhand::{Action, Actor, Answer, Circumstances, Effect, Field, Grant, Holder, Kind, OnBehalf, Place, Registry};
use evenhand::{Target, Undo, What, Where, decide, input_schema, output_schema};

#[derive(schemars::JsonSchema)]
struct AddItem {
    name: String,
}

static ADD: Action = Action {
    id: "item.add",
    alias: &[],
    says: &[("en", "Add to the shopping list")],
    input: input_schema::<AddItem>,
    output: output_schema::<Vec<String>>,
    effect: Effect::Change { target: Target::New("item"), undo: Undo::Never("this example cannot remove an item") },
    natures: &[],
    version: 1,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = Registry::new([&ADD])?;
    let add = registry.find("item.add").ok_or("unknown action")?;
    let home = Place { project: Field::Known("home".into()), ..Place::default() };
    let member = Actor::new(Kind::Person, "member", &["household"], home.clone())?;
    let helper = Actor::new(Kind::Agent, "helper", &["household"], home.clone())?;
    let for_member = OnBehalf::people(vec![member.clone()]).ok_or("not a person")?;
    // One grant, for both hands. `seen` stays empty: nobody has reviewed this action for agents yet.
    let (to, what) = (Holder::Role("household".into()), What::parse("item.*").ok_or("bad grant")?);
    let grants = [Grant { to, what, at: Where::OwnProject, own_only: false, answer: Answer::Do, seen: [].into() }];
    let ask = |who, behalf| decide(who, behalf, add, &home, &grants, &Circumstances::default());

    let mut list = Vec::new();
    if ask(&member, &for_member).answer() == Answer::Do {
        let input = AddItem { name: "apples".into() };
        list.push(input.name);
    }
    println!("list: {list:?}, agent for the member: {:?}", ask(&helper, &for_member));
    println!("agent for someone unknown: {:?}", ask(&helper, &OnBehalf::Unknown));
    Ok(())
}
