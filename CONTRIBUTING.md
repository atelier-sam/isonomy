# Taking part

Thank you for looking. The project is young, so one good question or one failing example can still change its shape.

## Three ways in

**Break it.** Write the smallest program where an agent gets more than the person it works for, or where leaving something out opens more than
saying it. If it only weakens your own program, open an issue. If it could harm someone who uses the library, follow [SECURITY.md](SECURITY.md).

**Use it and tell us where it hurt.** A name you had to look up twice, an answer that surprised you, a case the table cannot express. Those reports
are worth as much as code.

**Build a piece.** See the list below, and open an issue before a large change so that nobody works for nothing.

## The code in five minutes

```mermaid
flowchart LR
  action["action.rs<br>what an action declares"] --> registry["registry.rs<br>the list, its checks,<br>the menu for screens and agents"]
  schema["schema.rs<br>shapes from Rust types"] --> action
  registry --> grant["grant.rs<br>actors, places, grants,<br>and decide()"]
  profiles["profiles.rs<br>ready-made grants"] --> grant
```

Start with [`household.rs`](crates/isonomy/examples/household.rs), then [How it decides](docs/how-it-decides.md), then `decide` at the end of
`grant.rs`. It is about 1,100 lines in all.

## Good places to start

- **A person who gets `no` everywhere.** `OnBehalf::Itself` means "a routine working alone", so a person passed that way gets nothing from a grant on
  `*`. It is easy to fall into. Make it clear, or impossible.
- **A sentence for each `no`.** `Reason` has a code. A screen needs words, in more than one language.
- **How fast is it?** Nobody has measured `decide` with 10, 1,000 and 100,000 grants.
- **"Never more than the person", drawn at random.** `silence.rs` does this for missing information. The same is wanted for people and their agents.

Larger pieces, to be discussed first: the gate, the requests waiting for a person, the journal, the HTTP and MCP adapters, and a page to try it in
the browser.

## Before you send a change

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --example household
```

- `unwrap`, `expect` and `panic` are refused in the library, and `unsafe` is forbidden.
- A comment says why, not what.
- If an answer changes, `docs/how-it-decides.md` changes in the same commit.
- Prefer the answer that opens less. If a case is unclear, it is `ask` or `no`.
- Code written with an agent is welcome. You have read it, you understand it, and you answer for it.

## How a change reaches the main branch

This repository is published by a robot from the project's own forge, after a check for secrets and private data. So a pull request is not merged with
the button here. A maintainer applies your commits on the forge with your name on them, the robot publishes them, and your pull request is closed with
a link to the result.

Your contribution is licensed under MIT or Apache-2.0, like the rest, with no other condition.

## Between us

Talk about the code, not the person. Assume the other one read as carefully as you did. Maintainers may hide or remove what is hostile.
