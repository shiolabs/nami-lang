<p align="center">
  <img src="docs/readme/hero.png" width="100%" alt="nami's language. Your computer, in a file you can read. Beside it, a file: from nixpkgs import firefox and python3; system laptop, with timezone Europe/Copenhagen, packages firefox and python3 3.12.">
</p>

<p align="center">
  <a href="docs/language.md">The language</a> ·
  <a href="examples">Examples</a> ·
  <a href="docs/grammar.md">Grammar</a> ·
  <a href="editors">Editors</a> ·
  <a href="https://github.com/shiolabs/nami">nami</a>
</p>

This is the language [nami](https://github.com/shiolabs/nami)'s files are written in. One file says what a computer, a person's setup, a project or a package is, and nami makes it so.

**Status:** new. nami reads it from its next release on, and words can still change.

## Learn it in a minute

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

- **One thing to a line.** A name, then its value or a `{ }` block.
- **Every package is imported**, so you can see where it comes from.
- **A version goes after the name**, where the package is listed. nami takes the newest one that starts with it, and says which there are if there's none.
- **A package's settings are in its block.** Here nami writes `/etc/gitconfig` in git's own format.
- **Where order counts, it's a list in `[ ]`:** `cargo-flags ["--features" "pcre2"]`.
- **`//` starts a comment.**

There are no variables, conditions, loops or functions. What the file says is what you get.

## Mistakes are found before anything changes

Each says the line, what's wrong and what to do:

```txt
user.nami:3: ripgrep: where is it from?
  Import it at the top: from nixpkgs import ripgrep

system.nami:4: timezone takes one value
  Several go in { }, one to a line.
```

## Try it

You need Rust. nami itself isn't needed.

```sh
git clone https://github.com/shiolabs/nami-lang && cd nami-lang
cargo run -- check examples/laptop.nami   # what's wrong, if anything
cargo run -- json examples/laptop.nami    # what the file says, as JSON
```

## Use it in a program

```sh
cargo add --git https://github.com/shiolabs/nami-lang
```

```rust
let mut setup = nami_lang::from_str(&text)?;   // the file, as a value
setup["timezone"] = "UTC".into();
let text = nami_lang::put(&text, &setup)?;     // the file, with that one line changed
```

`put` changes only the lines that differ. Your comments, order and layout stay.

## Ideas

Is a word unclear, or something hard to write? [Open an issue](https://github.com/shiolabs/nami-lang/issues) with the file you'd like to be able to write.

MIT licence.
