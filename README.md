# nami's language

What a computer, a person's setup or a package is, in plain words. nami reads it and makes it so.

```
from nixpkgs import {
	firefox
	python3
	cups
}

system laptop {
	packages {
		firefox
		python3 3.12
	}
	exclude cups
}
```

It describes, and never runs: no variables, conditions, loops or functions.

## Reading it

One rule: a line is a name, with a value or a block after it when it takes one.

| Written | Means |
|---|---|
| `timezone Europe/Copenhagen` | One thing to a line. The word decides what it takes. |
| `packages { ... }` | A set of names, each once. A set of one needs no `{ }`. |
| `firefox`, `python3 3.12`, `git { ... }` | In a set: a name, a name at a version, a name with its own setup. |
| `"..."` | Text. `\n`, `\t`, `\"` and `\\` are escapes. |
| `` `...` `` | Text as it is. Long text ends at a backtick on a line of its own, and is indented as that is. |
| `[ ... ]` | A list in another program's settings, where order counts. nami's own are always sets, in `{ }`. |
| `secret "..."` | A sealed secret. |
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

## The words

| Word | Means |
|---|---|
| `packages` | What is installed. |
| `exclude` | What isn't, even if a package lists it. In a program's own block, `docker { exclude setup }` is the program without the setup nami has for it. |
| `version`, `source` | A package's release, and where it comes from. |
| `provides` | A part of the computer a package can be, and what that needs: `provides desktop { session ... lock-command ... }`, `provides login-screen { service ... }`, `provides kernel { package-set ... }`, `provides distribution { id ... name ... }`. |
| `desktop`, `login-screen`, `kernel` | The one a computer has: a package that provides one. |
| `requires` | What must be present to build or run it. |
| `runtime-requires` | What it opens only while it runs, when nami can't find that out itself. |
| `build`, `install` | The commands that do, if the standard ones don't fit. |
| `services` | Programs systemd runs in the background. |
| `files` | Files placed on the system. |
| `settings` | Values in the desktop's settings database. |
| `environment` | Environment variables. |
| `authentication` | The rules for checking who someone is (PAM). |

`` test `command` "expected" `` is a command and what it has to say, a regular expression. In a package it's run on what was
built, and one that doesn't pass isn't kept; in a file of tests, on the computer. By a name: `test "it runs" { command ... expect ... }`.

Under a person in `users`: `admin`, `name`, `groups`, and `ssh-key`, the line of their .pub file.

## A distribution of your own

It's a package like any other, that says who it is and lists what it's made of: `examples/distribution`.
Someone's computer lists it, and adds their own.

## In a program

`nami_lang::from_str(text)` is the file as a value. `nami_lang::put(text, &value)` is the text with that
value instead: only the lines that differ change, and comments, order and layout stay.

## Not yet

A formatter. Editor support. The words can still change.
