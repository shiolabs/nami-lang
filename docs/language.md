# The language

What a file can say. The [grammar](grammar.md) is a page of its own.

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
}
```

## Reading it

One rule: a line is a name, with a value or a block after it when it takes one.

| Written | Means |
|---|---|
| `timezone Europe/Copenhagen` | One thing to a line. The word decides what it takes. |
| `packages { ... }` | A set of names, each once and on a line of its own. |
| `firefox`, `python3 3.12`, `git { ... }` | In a set: a name, a name at a version, a name with its own setup. |
| `"..."` | Text. `\n`, `\t`, `\"` and `\\` are escapes. |
| `` `...` `` | Text as it is. Long text ends at a backtick on a line of its own, and is indented as that is. |
| `[ ... ]` | A list, where order counts and a value can come twice: `cargo-flags ["--features" "pcre2"]`. |
| `true`, `false`, `none`, `22`, `1.5` | Yes, no, nothing and numbers. In quotes they're text. `1.10` in another program's settings is a mistake, since as a number it's 1.1: write `"1.10"` or `1.1`. |
| `secret "..."` | A sealed secret. |
| `gvariant "..."` | In `settings`: a value in GVariant's own notation, for a type the others can't say. |
| `from nixpkgs import firefox` | Where a package comes from. Every package is imported; several go in `{ }`, and `as` gives one another name. |
| `from flathub import org.gimp.GIMP as gimp` | The other sources: `nami` (what only nami has), `flathub`, `aur`, `cask`, `formula`, `appstore`, `pypi`, `npm`, `crates`, `go`, `gem`, `dotnet`, `hackage` and `luarocks`. |
| `from ./desktops import hyprland-desktop` | One from a folder, or from `github.com/owner/name`. |
| `from nami import postgres` | In a project's `services`: a service nami has. From a file of yours: `from ./services import postgres`. One the project says itself, `web { run ... }`, needs no import. |
| `// ...` | A comment. |

A file holds one of these, or any number of `test`s:

| Block | Is |
|---|---|
| `system` | A computer. Its name can be left out. |
| `user` | A person's setup on it. |
| `package` | A package: how it's built, what it sets up, or both. |
| `setup` | What several computers or people share. |
| `project` | A project's tools, tasks and services. |
| `service` | One service of a project. |
| `plugin`, `theme` | A plugin or a theme of namiOS's desktop. |
| `agents` | What AI agents may change without asking. |

## Versions

`python3 3.12` is the newest version that starts with 3.12, part by part: 3.12 and 3.12.11, never 3.120. `python3 3.1` isn't 3.10. If there's none, nami says which there are.

The file says which versions will do. `nami.lock`, which nami writes beside it, says exactly which one it is, down to the build, and for an import from `github.com/owner/repo` the commit. It stays that one until you update. Keep the lock in git with the file, and everyone gets the same.

## The words

### In every kind of block

| Word | Means |
|---|---|
| `packages` | What is installed. |
| `exclude` | What isn't, even if a package lists it. In a program's own block, `docker { exclude setup }` is the program without the setup nami has for it. |
| `environment` | Environment variables. Their values are text. |
| `files` | Files put in place: their text, or another program's settings, written in its format. |
| `services` | In a computer, a person's setup or a package: programs systemd runs. In a project: programs that run while you work on it. |

### A computer: `system`

| Word | Means |
|---|---|
| `timezone`, `language`, `keyboard` | The computer's own. Its name is the block's: `system laptop`. |
| `desktop`, `login-screen`, `kernel` | The one it has: a package that provides one. |
| `users` | Its people. Under each: `admin`, `name`, `groups`, `exclude`, and `ssh-key`, the line of their .pub file. |
| `settings` | Values in the desktop's settings database. |
| `updates`, `cleanup`, `history`, `caches`, `unfree` | How nami looks after it. |

### A person: `user`

| Word | Means |
|---|---|
| `aliases` | Shell aliases. |
| `shell` | Lines for their shell's start-up file. |
| `namios` | Their desktop on namiOS: `dock`, `bar`, `launcher` and the rest. |

### In a package's own block, where it's listed

| Word | Means |
|---|---|
| `version` | The same as after its name, when it has a block: `python3 { version 3.12 }`. |
| `with` | Python packages for that Python: `python3 { with { numpy } }`. |
| `login-shell` | On a shell: it's the person's. |
| a path | That file, as in `files`. |

### A package: `package`

| Word | Means |
|---|---|
| `version`, `source` | Its release, and where it comes from. |
| `extends` | A nixpkgs package to rebuild with the changes here. |
| `requires` | What must be present to build or run it. |
| `runtime-requires` | What it opens only while it runs, when nami can't find that out itself. |
| `patches` | Applied in this order. |
| `build-system` | `cargo`, `go`, `python`, `node`, `meson`, `cmake`, `autotools` or `make`, when its files shouldn't decide. |
| `unpack`, `configure`, `build`, `check`, `install` | The commands for that step, if the standard ones don't fit. |
| `configure-flags`, `cmake-flags`, `meson-flags`, `make-flags`, `cargo-flags`, `go-flags` | Flags for those programs, in order. |
| `build-environment` | Environment variables for the build. |
| `provides` | A part of the computer it can be, and what that needs: `provides desktop { session ... lock-command ... }`, `provides login-screen { service ... }`, `provides kernel { package-set ... }`, `provides distribution { id ... name ... }`. |
| `authentication` | The rules for checking who someone is (PAM). |
| `setuid` | Its programs that run as root. |
| `groups` | Groups the computer's people join: `everyone` or `admins`. |
| `libraries` | Packages whose libraries programs built for other distributions can use. |
| `name-lookup` | Ways to look up a computer's name before DNS. |
| `boot` | What starts before the disk is there: `microcode`, `initrd-programs`, `initrd-modules` and `kernel-options`. |
| `drivers` | Packages with drivers: `firmware`, `graphics`, `graphics-32bit` and `kernel-modules`. |
| `hardware` | The devices it's for, by `pci` and `usb` id. |

### A project: `project`

| Word | Means |
|---|---|
| `tasks` | Named commands: `test "cargo test"`. In a block: `run`, `description` and `depends`, the tasks to run first. |
| `develop` | Whether it has a compiler and its libraries' headers. nami works it out from the packages. |
| `bundle` | How `nami bundle` makes the project one file, where its own files don't say. |

### A project's service: `service`

| Word | Means |
|---|---|
| `about` | What it is, in a few words. |
| `init` | The commands before its first start. |
| `run`, `args` | Its command, and more arguments for it. |
| `ready` | A command that succeeds once it's ready. `ready-timeout` is how long that may take. |
| `port`, `ports` | Its port, and more of them by name. |
| `restart`, `stop-signal`, `dir`, `as-root` | How it runs. |
| `exports` | Variables it gives the project. |

A service's commands and variables can have these names in braces, which nami fills in:

| Name | Is |
|---|---|
| `{state}` | The service's own folder, where it keeps its data. |
| `{sockets}` | A folder for its sockets. |
| `{port}`, `{port.<name>}` | Its port, and the one with that name in `ports`. |
| `{project}`, `{project.dir}` | The project's name, and its folder. |

There are no others, and you can't add any. `{{port}}` is the text `{port}`.

`nami options` lists the rest of the settings, each with an example.

## Tests

`` test `command` "expected" `` is a command and what it has to say, a regular expression. In a package it's run on what was
built, and one that doesn't pass isn't kept; in a file of tests, on the computer. By a name: `test "it runs" { command ... expect ... }`.

## A distribution of your own

It's a package like any other, that says who it is and lists what it's made of: `examples/distribution`.
Someone's computer lists it, and adds their own.
