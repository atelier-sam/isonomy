<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/art/logo-dark.svg">
    <img src="docs/art/logo-light.svg" alt="isonomy" width="380">
  </picture>
</p>

<h3 align="center">People and agents. The same buttons, the same rights.</h3>

<p align="center">
  A Rust library that answers one question: may this person, or this agent, do this, here, now?<br>
  From the Greek <em>isonomia</em>, the same law for everyone.
</p>

<p align="center">
  <a href="https://crates.io/crates/isonomy"><img src="https://img.shields.io/crates/v/isonomy.svg" alt="crates.io"></a>
  <a href="https://docs.rs/isonomy"><img src="https://img.shields.io/docsrs/isonomy" alt="docs.rs"></a>
  <img src="https://img.shields.io/badge/rust-1.90%2B-8a6d3b" alt="Rust 1.90 or newer">
  <img src="https://img.shields.io/badge/unsafe-forbidden-3f7f5f" alt="unsafe code is forbidden">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-5b6472" alt="MIT or Apache-2.0"></a>
</p>

<p align="center">
  <a href="#what-is-different">What is different</a> ·
  <a href="#try-it">Try it</a> ·
  <a href="docs/how-it-decides.md">How it decides</a> ·
  <a href="https://docs.rs/isonomy">API</a> ·
  <a href="#where-it-stands">Where it stands</a> ·
  <a href="CONTRIBUTING.md">Take part</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/art/table-dark.svg">
    <img src="docs/art/table-light.svg" width="880" alt="One table of grants. Alma, a person, and helper, her agent, get the same answers. After reading a web page, the agent must ask before writing to someone or paying. For nobody known, every answer is no.">
  </picture>
</p>

> [!WARNING]
> Early. The API will change, and nobody outside the project has audited it. Do not let it guard anything that matters yet.

## Why

A program has buttons for people. Then an agent arrives, and it gets its own tools, with its own rules. Now there are two lists of what can be
done and two ideas of who may do it. They drift apart, and one day the agent can do something the person could not, or the reverse.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/art/idea-dark.svg">
    <img src="docs/art/idea-light.svg" width="880" alt="Usually, buttons and agent tools carry their own rules and drift apart. With isonomy, both call one action, judged against one table: do, ask or no.">
  </picture>
</p>

Write each action once. Judge everyone against the same table. No action ever says "if this is an agent".

## What is different

Good tools already exist on both sides. Policy engines know who may do what. Agent SDKs know how to pause and ask. Isonomy puts the two in one place, for
people as well as agents, and turns the careful choices on from the start.

| | Policy engines<br><sub>Cedar, Cerbos, OpenFGA, SpiceDB, Casbin</sub> | Approvals in agent SDKs<br><sub>OpenAI Agents SDK, Vercel AI SDK</sub> | Isonomy |
|---|---|---|---|
| **Judges** | people, services, agents | the agent's tool calls | people, services, agents |
| **Answers** | yes or no <sup>1</sup> | run it, or wait for someone | `do`, `ask` or `no` |
| **An agent never gets more than its person** | possible: you write the policy, or [make a second check](https://openfga.dev/docs/modeling/agents/task-based-authorization) | left to your program | built in, [checked at random](crates/isonomy/tests/never_wider.rs) |
| **Asks again after reading a web page or an e-mail** | you write it | [you write the condition](https://openai.github.io/openai-agents-js/guides/human-in-the-loop) | on by default, once your program says what was read, or does not know |
| **Asks again when an action has changed** | you keep track | you keep track | on by default |
| **Maturity** | years of use, many programs and objects | shipped with the SDK | **early, one Rust program, no outside audit** |

<sub>1. SpiceDB can also answer that it depends on something missing from the request. Read in their public documentation in December 2026. If we got one
wrong, please open an issue.</sub>

**Choose something else when it fits better:**

- [OpenFGA](https://github.com/openfga/openfga) or [SpiceDB](https://github.com/authzed/spicedb), for permissions that follow relations between many objects, served to many programs.
- [Cedar](https://github.com/cedar-policy/cedar), for a policy language that can be analysed.
- [Cerbos](https://github.com/cerbos/cerbos), for policies in YAML, answered by a separate service.
- [Casbin](https://github.com/apache/casbin-rs), for choosing among several access control models.
- The approvals of your agent SDK alone, if only an agent ever acts and nobody clicks the same buttons.

## Try it

The picture above is not a mock-up. It is what this prints:

```sh
git clone https://github.com/atelier-sam/isonomy && cd isonomy
cargo run --example household
```

```text
                          alma                 helper, for alma     ...after a web page  ...for nobody known
Read the shopping list    do                   do                   do                   no
Add to the shopping list  do                   do                   do                   no
Write to the neighbours   do                   do                   ask                  no
Pay a bill                do                   do                   ask                  no
Change who may do what    do                   no                   no                   no
```

The whole table behind it is two lines, written for a role that Alma and her agent share:

```rust
let grants = [grant("*")?, grant("grant.change")?]; // household, in its own project: do
```

The second line is there because `*` does not include changing grants: that has to be named.

Nobody wrote a rule for the web page, for the stranger, or to keep the agent away from the table itself. Those come with the library.
See [`household.rs`](crates/isonomy/examples/household.rs).

## What you get

| | |
|---|---|
| **Three answers** | `do`, `ask` or `no`. Nothing written means `no`, and a `no` always wins. |
| **Never more than the person** | An agent acting for someone is judged, then that person is, and the strictest answer wins. If nobody knows for whom it acts: `no`. |
| **Careful after reading the outside world** | Once text from a web page or an e-mail is in the conversation, an agent gets `ask` for every action you declared as sending, paying, erasing, sharing or using a key. The same when your program does not know. A person can switch each of these cautions off. |
| **An old yes does not cover a new action** | A grant notes the actions as they were when it was set. Change an action's input or effect, or add a new one, and the agent asks again, unless a person switched that caution off. |
| **Some things stay with people** | Answering someone else's request, or changing a grant: an agent is refused, even if a grant names it. |
| **One menu for both** | `registry.allowed(..)` lists what an actor may do, refusals included. Draw your buttons from it, and give the same list to the agent. |
| **Actions that describe themselves** | Input and output schemas come from your Rust types. An action that changes something must say how to undo it, or why it cannot be undone. |
| **Typos do not look like closed doors** | `"item.ad" covers no action, did you mean "item.add"?` |

It is small enough to read in one sitting: about 1,100 lines, no `unsafe`, no network, no database, no server.

## Use it

```sh
cargo add isonomy schemars
```

An action is declared once, next to the code that does it:

```rust
static PAY: Action = Action {
    id: "bill.pay",
    alias: &[],
    says: &[("en", "Pay a bill")],
    input: input_schema::<PayBill>,
    output: output_schema::<Receipt>,
    effect: Effect::Change { target: Target::New("payment"), undo: Undo::Never("the bank has it") },
    natures: &[Nature::Pay],
    version: 1,
};
```

Then the button and the agent's tool go through the same call:

```rust
let pay = registry.find("bill.pay").ok_or("unknown action")?;
match decide(&actor, &on_behalf, pay, &place, &grants, &circumstances) {
    Decision::Do => pay_the_bill(input),
    Decision::Ask => ask_someone_who_may(input),
    Decision::No(reason) => refuse(reason.code()),
}
```

Your program builds the actor and says for whom it acts. Never let the model fill those in. A person clicking a button acts for themselves:
`OnBehalf::people(vec![actor.clone()])`, which gives nothing back if the list is empty or holds something other than a person.

[`shopping_list.rs`](crates/isonomy/examples/shopping_list.rs) is a complete program with one action.

## Where it stands

Isonomy decides. It does not yet enforce: your program has to call `decide` before acting.

- [x] Actions, actors, grants, and the decision
- [x] The menu for screens and agents, and two ready-made profiles
- [ ] **The gate**: check the input, decide, write and give a receipt, in one place
- [ ] Requests waiting for a person, and their answers
- [ ] A journal of who did what, for whom
- [ ] Adapters for HTTP and MCP
- [ ] Try it in the browser, with the real code

## Take part

The most useful thing today is to try to break it: a case where an agent gets more than its person is a bug we want to know about.
[CONTRIBUTING.md](CONTRIBUTING.md) says how the code is laid out, what to start with, and how a change reaches the main branch.
For a security problem, see [SECURITY.md](SECURITY.md) first.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
Copyright 2026 The Isonomy contributors.
