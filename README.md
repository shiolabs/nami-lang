<p align="center">
  <img src="docs/readme/hero.png" width="100%" alt="nami's language: a declarative language for packages, systems and projects. Explicit imports, static checks, no evaluation step.">
</p>

<p align="center">
  <a href="docs/language.md">The language</a> ·
  <a href="examples">Examples</a> ·
  <a href="docs/grammar.md">Grammar</a> ·
  <a href="editors">Editors</a> ·
  <a href="https://github.com/shiolabs/nami">nami</a>
</p>

A declarative language for packages, systems and projects. Used by [nami](https://github.com/shiolabs/nami) since 0.40.0. Parser and checker in Rust.

**Status:** alpha. Keywords can change.

## Syntax

```hcl
from nixpkgs import {
    firefox
    python3
    git
}

system laptop {
    timezone Europe/Copenhagen
    packages {
        firefox
        python3 3.12
        git {
            /etc/gitconfig {
                init {
                    defaultBranch "main"
                }
            }
        }
    }
    users {
        ada {
            admin true
        }
    }
    services {
        cups.socket  // printing
    }
}
```

- One statement per line: a name, then a value or a `{ }` block.
- An import binds a package name to its source. An undefined name is an error. So is an unused import.
- A version constraint follows the package name and matches by component prefix: `3.12` matches 3.12.11, not 3.120.
- A path in a package's block is a managed file, written in the program's own format.
- `{ }` holds unordered, unique names. `[ ]` holds ordered values: `cargo-flags ["--features" "pcre2"]`.
- `//` starts a comment.

No variables, conditions, loops or functions. No evaluation step.

## Static checks

Syntax, names and types are checked before anything is applied:

```txt
user.nami:3: ripgrep: where is it from?
  Import it at the top: from nixpkgs import ripgrep

system.nami:4: timezone takes one value
  Several go in { }, one to a line.
```

## Command line

Requires Rust, not nami.

```sh
git clone https://github.com/shiolabs/nami-lang && cd nami-lang
cargo run -- check examples/laptop.nami   # print errors
cargo run -- json examples/laptop.nami    # print as JSON
```

## Library

```sh
cargo add --git https://github.com/shiolabs/nami-lang
```

```rust
let mut setup = nami_lang::from_str(&text)?;   // parse to a value
setup["timezone"] = "UTC".into();
let text = nami_lang::put(&text, &setup)?;     // write the change back
```

`put` rewrites only the lines that differ. Comments, order and layout are preserved.

## Feedback

[Open an issue](https://github.com/shiolabs/nami-lang/issues) with an example of the file you want to write.

MIT licence.
