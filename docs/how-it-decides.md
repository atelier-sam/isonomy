# How it decides

One function, [`decide`](../crates/isonomy/src/grant.rs), and no other rule anywhere. It reads nothing and stores nothing: everything it needs is
in its arguments.

| Argument | What it says | Who fills it in |
|---|---|---|
| `actor` | A person, an agent or a service, with its roles and its place | Your program, from the session |
| `behalf` | For whom the actor works | Your program, never the model |
| `d` | The action, as the registry declared it | The registry |
| `p` | Where the thing is, and who holds it | Your program |
| `grants` | The lines of the table | Your storage |
| `c` | Is outside text in the conversation? Which cautions did a person switch off? Which creations did a person just refuse? | Your program |

## The path

```mermaid
flowchart LR
  A[Request] --> B{Answers someone else's<br>request, or changes a grant?}
  B -- "yes, and not a person" --> N1[no: people_only]
  B -- otherwise --> C{For whom?}
  C -- nobody knows --> N2[no: unknown_behalf]
  C -- known --> D[Judge the actor]
  D --> E[Judge each person<br>it acts for]
  E --> F[Keep the strictest]
  F --> G([do / ask / no])
```

The actor and each person are judged the same way, on the same table:

1. Take the grants that apply to them, to this action, in this place.
2. One of them says `no`? Then it is `no` (`closed`). A more precise `do` does not get around it.
3. Nothing opens the action? Then it is `no` (`nothing_written`).
4. A more precise grant sets a wider one aside. Among those left, the strictest answer wins.
5. If that is `do` and the one being judged is not a person, look at the cautions below. One of them holds: `ask`.

Some grants are too wide to open some doors, though they can still close them:

- Answering someone else's request, or changing a grant, opens only with a grant that names that action. `*` does not, even for a person.
- An actor working alone, on a routine or a mandate, gets nothing from `*` or `@read`. It needs grants that say what they are for.

If a person it acts for gets `no`, the answer is `no` (`not_theirs`): nobody obtains through an agent what they could not do themselves.

A creation a person has just refused to an agent comes back as `ask` at best, under any of its names, so that the person sees it again.

## The cautions

They only ever turn a `do` into an `ask`, only for agents and services, and a person can switch each one off.

| Caution | Holds when |
|---|---|
| `new` | The action is new, or has changed, since the grant was set |
| `rule` | The action changes a working rule |
| `send`, `erase`, `pay`, `access`, `key` | The action does that, and text from outside may be in the conversation. Not knowing counts as yes |

"Changed" means its input, its effect, its natures, its version, or the action that undoes it. A change in the output, the target or the sentences
is not seen: raise `version` when it matters.

## Never more than the person

An agent acting for several people gets the strictest of their answers and its own. [`never_wider.rs`](../crates/isonomy/tests/never_wider.rs)
checks this on tables of grants drawn at random. A routine working by itself acts for nobody, so there is nobody to compare it with: only the grants
of its own post open anything to it.

## Not knowing never helps

What is unknown about a place counts against the actor: a restriction holds, and only a grant that holds everywhere opens. Leaving something out
must never give more than saying it. [`silence.rs`](../crates/isonomy/tests/silence.rs) checks this on tables of grants drawn at random.

## What it cannot know

- Whether your program called `decide` at all. There is no gate yet.
- Whether the actor you built is the right one.
- Whether a place or a holder named in a grant exists. `Grant::new` refuses a grant that covers no action, and nothing more.
- Two names can read the same on a screen: letters from two alphabets look alike, and an accent can be written in two ways. Show the kind and the
  project next to the name.
