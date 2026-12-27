<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme/logo-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="docs/readme/logo-light.png">
    <img src="docs/readme/logo-any.png" width="64" height="64" alt="The nami language">
  </picture>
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
}

system laptop {
  timezone Europe/Copenhagen
  packages {
    firefox
    python3 3.12
  }
  users {
    ada {
      admin true
    }
  }
  services {
    cups.socket
  }
}
```

- One statement per line: a name, then a value or a `{ }` block.
- An import binds a package name to its source. An undefined name is an error. So is an unused import.
- A version constraint follows the package name and matches by component prefix: `3.12` matches 3.12.11, not 3.120.
- A path in a package's block is a managed file, written in the program's own format.
- `{ }` holds unordered, unique names. `[ ]` holds ordered values: `cargo-flags ["--features" "pcre2"]`.
- `//` starts a comment.

## One condition, no loops

The file is data. nami reads it and does not run it. There are no variables, loops or functions. `on` selects lines by system, processor or computer name:

```hcl
user ada {
  packages {
    ripgrep
  }
  on macos {
    packages {
      rectangle
    }
  }
  on linux arm {
    environment {
      SCALE "2"
    }
  }
}
```

| Property | Reason |
|---|---|
| Checked in full | `nami check` reads every `on` block on every computer: syntax, keys, types and imports. In a language with evaluated conditions, an error in a branch can appear only on the computer that takes it. |
| One line, one effect | An `on` block only adds. A key with two values is an error that names both lines. `nami why` names the line of each package, file and service. |
| Editable by programs | `nami install`, the nami app and agents change single lines and keep comments, layout and `on` blocks. The result of a loop has no line to change. |
| Same input, same result | `on` tests three fixed facts: the system, the processor and the computer's name. With `nami.lock`, they determine the result. A file cannot read the time, the network, environment variables or installed programs. |

The cost is repetition. Instead of a loop or another condition:

| Case | Write |
|---|---|
| The same packages in several files | A [shared set](https://namios.dev/docs/nami/config-repos), listed in each file |
| Computers that differ | `on` for a few lines, a folder for each computer in a [config repo](https://namios.dev/docs/nami/config-repos) for more |
| Generated configuration | A program in any language writes the file. `nami check` validates it. |

## Static checks

Syntax, names and types are checked before anything is applied:

```txt
user.nami:2:3: git is imported and never used
  List it under packages, or take the import out.
user.nami:8:5: rg: where is it from?
  Import it at the top: from nixpkgs import rg
```

Every mistake in a file is reported in one run, with its line and column.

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
let found = nami_lang::mistakes(&text);         // every mistake, with line and column
```

`put` rewrites only the lines that differ. Comments, order and layout are preserved.

## Feedback

[Open an issue](https://github.com/shiolabs/nami-lang/issues) with an example of the file you want to write.

MIT licence.
