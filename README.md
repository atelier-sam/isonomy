# Isonomy

From the Greek "isonomia": the same law for everyone.

**Early. The API will change. Not audited.**

## The problem

A program has buttons for people. Then an agent arrives, and it gets its own set of tools with its own rules. Now there are two lists of what
can be done and two ideas of who may do it, and they drift apart.

## The idea

Write each action once, and judge everyone against the same table.

- An **action** is what can be done: its input, its output, whether it changes something, and how to undo it.
- An **actor** is a person, an agent or a service. An agent also says on whose behalf it acts.
- A **grant** is data: this actor or role, on this action, in this place, gets `do`, `ask` or `no`.

Nothing written means `no`. A `no` always wins. When an agent acts for a person, both are judged and the strictest answer wins. What is not
known about a place counts against the actor: a restriction holds, and only a grant that holds everywhere opens.

An action that is new, or has changed since the grant was set, comes back as `ask` for an agent, unless a person has switched that caution off.
"Changed" means its input, its effect, its natures, its version, or the action that undoes it. A change in the output, the target or the
sentences is not seen: raise the version when it matters.

Two natures are for people only in this version: `decide` (answering someone else's request) and `govern` (changing a grant or a protection, creating
or replacing a key). An agent or a service is refused, even when a grant names the action.

## Example

One action, one grant, a person and an agent. Run it with `cargo run --example shopping_list`.

```rust
use isonomy::{Action, Actor, Answer, Circumstances, Effect, Field, Grant, Holder, Kind, OnBehalf, Place, Registry};
use isonomy::{Target, Undo, What, Where, decide, input_schema, output_schema};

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
    // One grant, for both hands. It notes the actions it covers today: a new or changed one will ask first.
    let (to, what) = (Holder::Role("household".into()), What::parse("item.*").ok_or("bad grant")?);
    let grants = [Grant::new(&registry, to, what, Where::OwnProject, Answer::Do)?];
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
```

It prints:

```text
list: ["apples"], agent for the member: Do
agent for someone unknown: No(UnknownBehalf)
```

Setting the grant notes the actions it covers today, as they are. The day "add" changes, or another `item.*` action appears, the agent gets `Ask`
until someone sets the grant again. Store the note with the grant, and read it back with `Grant::from_stored`.

Show `registry.covered(&what)` to whoever is about to set a grant. `Grant::new` refuses one that covers no action, so a mistyped `no` cannot pass for
a closed door: `"item.ad" covers no action, did you mean "item.add"?`. It cannot check the place or the holder, which only your program knows.

Two names can read the same on a screen: letters from two alphabets look alike, and an accent can be written in two ways. Show the kind and the
project next to the name.

## What does not exist yet

This crate only decides. It does not enforce anything: your program has to call `decide` before acting, and it alone builds the actors. There is no

- gate that checks the input, decides, writes and gives a receipt;
- storage for requests waiting for an answer;
- journal;
- tool search for agents;
- HTTP or MCP adapter.

`decide` says `Ask`; asking someone, and keeping their answer, is up to you for now.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
Copyright 2026 The Isonomy contributors.
