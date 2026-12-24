flagged_update_args := '''
    [.vulnerabilities.list[], .warnings[][]]
    | map("\(.package.name)@\(.package.version)")
    | unique
    | map("-p", .)
    | if . == [] then ["--workspace"] else . end
    | .[]
'''

# Install the tools the other recipes need, and build the release binary the Stop hook runs.
prerequisites:
    cargo install cargo-audit
    cargo install --locked cargo-nextest
    cargo install cargo-edit
    brew install jq
    cargo install --git https://github.com/mikemoraned/doclinks
    just build

build:
    cargo build --release

test: test-doc-links
    cargo nextest run

# Check that every link between the docs, and between the shared Claude Code files, resolves.
test-doc-links:
    doclinks . .claude/shared

# Report every pinned crate with a newer release.
outdated:
    cargo upgrade --dry-run --incompatible --pinned

# Check every crate in Cargo.lock against the RustSec advisory database.
audit:
    cargo audit

# Update each crate the audit flags to its newest compatible release, then list what still needs a bigger move.
audit-update:
    CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow cargo update $(cargo audit --json | jq -r '{{ flagged_update_args }}')
    just audit
