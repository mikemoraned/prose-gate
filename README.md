# prose-gate

A Claude Code Stop hook. A session that changed prose has to have invoked the skills the prose
rules live in, and this reports when one of them was never called.

## What it does

The hook reads its payload on stdin and prints a blocking decision when both of these hold:

- a file matching `--glob` has changed in the repository, staged, unstaged or untracked; and
- a skill named by `--require` appears nowhere in the session transcript.

The decision names the skills that are missing and the files that changed. Claude then invokes
what it missed and takes the prose through those rules, or says the change carries no prose.

Anything the gate cannot establish leaves the session alone: a payload it cannot parse, a
directory outside a repository, an unreadable transcript, a git that fails. A gate that blocks on
its own confusion costs more than the rule it guards.

## Reading a transcript

A transcript is JSON Lines. The gate counts a skill as invoked where an object carries
`"type": "tool_use"`, `"name": "Skill"`, and a string under `input.skill` naming it. Each of the
three matters:

- The transcript holds the *definition* of the Skill tool as well as every call of it, and the
  definition names the tool too. It declares `skill` as a schema rather than a string, so reading
  the string tells a call from a declaration.
- Prose that names a skill reaches the transcript whenever a session reads the file it sits in —
  including the rule this gate enforces. Quoting a rule therefore satisfies nothing.

The search walks the whole of each line rather than a fixed path into it, so nesting can move.
Unparseable lines are skipped, since a transcript is written as the session runs and its last
line can be half-written.

## Installing it

Install it once per machine:

    cargo install --git https://github.com/mikemoraned/prose-gate

The binary lands in `~/.cargo/bin`. A project wires it as a Stop hook in `.claude/settings.json`,
naming each skill to require:

```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "prose-gate --require <skill> --require <skill>",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

`--glob` takes a git pathspec for the files that count as prose, and defaults to `*.md`.

## Working on it

    just prerequisites   # cargo-audit, cargo-edit, jq, and the release binary the hook runs
    just build           # the release binary
    just test            # the tests
    just outdated        # each pinned crate with a newer release
    just audit           # each crate in Cargo.lock against the RustSec advisory database

If `just audit` flags a crate, run `just audit-update`, and commit the changed `Cargo.lock` on its
own. That recipe moves each flagged crate to its newest compatible release, then audits again. A
crate the second audit still flags needs a major version or a dependent's upgrade.

The resolver skips a release less than seven days old, through `global-min-publish-age` in
`.cargo/config.toml`. `just audit-update` lifts that age for its own update, so a security fix
lands the day it is published.

## Limits

The transcript is written asynchronously, so a skill invoked moments before the hook fires can be
absent from the file. What bounds the cost of that is `stop_hook_active`, which the payload sets
once a Stop hook has blocked the turn already: the gate stands down when it is true, so a session
is blocked at most once and the stop that follows sees the flushed line. Reading it the other way
round — checking only when a block has already fired — blocks nothing ever, since the gate itself
is what sets the flag.
