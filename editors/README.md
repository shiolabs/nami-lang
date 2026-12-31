# Editors

## VS Code

`vscode/` is an extension for VS Code: colours, brackets and indentation for `.nami` files. It isn't in the Marketplace yet. To use it now, link it and restart VS Code:

```sh
ln -s "$PWD/editors/vscode" ~/.vscode/extensions/shiolabs.nami-0.1.0
```

Its grammar, `vscode/syntaxes/nami.tmLanguage.json`, is a TextMate one, which many other editors read too.

## Zed

`zed/` is an extension for [Zed](https://zed.dev): syntax highlighting, comments, brackets, indentation and outline for `.nami` files, powered by the Tree-sitter grammar in `tree-sitter-nami/`.

To test it locally in Zed:

1. Open the Command Palette (`Cmd+Shift+P` / `Ctrl+Shift+P`) and run **`zed: install dev extension`**.
2. Select `editors/zed`.

See [`zed/README.md`](zed/README.md) for testing local uncommitted grammar changes and publishing to the official `zed-industries/extensions` registry.

GitHub shows `.nami` files in the colours of a language that's close. It adds a new language once enough public repositories use it.
