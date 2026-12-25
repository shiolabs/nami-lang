# Grammar

The rules nami reads a file by. What each word means is in [The language](language.md).

```ebnf
file      = { import | block | test } ;

import    = "from" source "import" ( name [ "as" name ]
          | "{" { name [ "as" name ] newline } "}" ) newline ;
source    = "nixpkgs" | "nami" | "flathub" | "aur" | "cask" | "formula" | "appstore"
          | "pypi" | "npm" | "crates" | "go" | "gem" | "dotnet" | "hackage" | "luarocks"
          | folder                        (* ./desktops, .. *)
          | "github.com/" owner "/" repo ;

block     = kind [ name ] body ;          (* only system and agents can go without a name *)
kind      = "system" | "user" | "package" | "setup" | "project"
          | "service" | "plugin" | "theme" | "agents" ;
test      = "test" text ( text | body ) ;

body      = "{" { line newline } "}" ;
line      = name [ value [ value ] ] ;    (* two values only for a few words, as provides *)
value     = word | text | secret | body | list ;
list      = "[" { value } "]" ;           (* another program's list *)
secret    = "secret" text ;

name      = word | text ;
word      = a run of characters without spaces, { } [ ] " or ` ;
text      = '"' characters '"'            (* \n \t \e \" \\ \u{...} are escapes *)
          | "`" characters "`"            (* as it is, on one line *)
          | "`" newline lines "`" ;       (* as it is, to a ` on a line of its own *)
comment   = "//" to the end of the line ;
```

- **A new line ends a line.** There are no commas or semicolons.
- **A file has one block**, or any number of tests.
- **A name is imported or an error.** So is an import nothing uses.
- **Text over several lines** is indented as far as the backtick that ends it. That much is left out of the text.
- **`true`, `false` and numbers** are what they look like. In quotes they're text.
