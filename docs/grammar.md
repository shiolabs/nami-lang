# Grammar

The keywords are defined in [The language](language.md).

```ebnf
file      = { import | block | test } ;

import    = "from" source "import" ( name [ "as" name ]
          | "{" { name [ "as" name ] newline } "}" ) newline ;
source    = "nixpkgs" | "nami" | "flathub" | "aur" | "cask" | "formula" | "appstore"
          | "pypi" | "npm" | "crates" | "go" | "gem" | "dotnet" | "hackage" | "luarocks" | "conda"
          | "swift"                       (* its names: github.com/owner/repo, gitlab.com/group/project *)
          | "github"                      (* owner/repo *)
          | "gitlab"                      (* group/project *)
          | "forgejo"                     (* server/owner/repo *)
          | folder                        (* ./desktops, .. *)
          | "github.com/" owner "/" repo ;

block     = kind [ name ] body ;          (* only system and agents can go without a name *)
kind      = "system" | "user" | "package" | "setup" | "project"
          | "service" | "component" | "theme" | "agents" ;
test      = "test" text ( text | body ) ;

body      = "{" { ( line | on ) newline } "}" ;
on        = "on" condition body ;         (* directly in system, user, project, package and setup *)
condition = system [ processor ] | processor | "host" name ;
system    = "macos" | "linux" ;
processor = "arm" | "x86" ;
line      = name [ value [ value ] ] ;    (* two values only for a few words, as provides *)
value     = word | text | secret | body | list ;
list      = "[" { value } "]" ;           (* where order counts *)
secret    = "secret" text ;

name      = word | text ;
word      = a run of characters without spaces, { } [ ] " or ` ;
text      = '"' characters '"'            (* \n \t \e \" \\ \u{...} are escapes *)
          | "`" characters "`"            (* unchanged, on one line *)
          | "`" newline lines "`" ;       (* unchanged, to a ` on a line of its own *)
comment   = "//" to the end of the line ;
```

- A newline terminates a statement. There are no commas or semicolons.
- A file has one block, or any number of tests.
- An undefined name is an error. So is an unused import.
- A multi-line raw string is dedented by the indentation of its closing backtick.
- `true`, `false` and numbers are literals. Quoted, they are strings.
- `on` is a condition only directly in the five kinds above, and only without quotes. Elsewhere it is a name.
