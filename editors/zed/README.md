# nami for Zed

Language extension for [nami](https://github.com/shiolabs/nami-lang) (`.nami`) files in [Zed](https://zed.dev): syntax highlighting, comments, bracket matching, auto-indentation, and outline support powered by the Tree-sitter grammar in `../tree-sitter-nami`.

## Test locally in Zed

1. Open Zed and run **`zed: install dev extension`** from the Command Palette (`Cmd+Shift+P` / `Ctrl+Shift+P`).
2. Select this directory (`editors/zed`).
3. Open any `.nami` file (for example in `../../examples/`).

> **Testing uncommitted local grammar changes:** Zed fetches the grammar from the `repository` and `rev` configured in `extension.toml`. To test local changes before pushing, temporarily change `repository` in `extension.toml` to a `file://` URL pointing at your clone (for example `file:///path/to/nami-lang`) and ensure the change is committed in that repo. Revert before publishing.

To inspect logs if the extension fails to build or load, run **`zed: open log`** in Zed or launch Zed from a terminal with `zed --foreground`.

## Publishing to `zed-industries/extensions`

After validating locally and pushing to `https://github.com/shiolabs/nami-lang`:

1. Pin `rev` in `extension.toml` to the full 40-character commit SHA containing `editors/tree-sitter-nami`.
2. Fork [`zed-industries/extensions`](https://github.com/zed-industries/extensions).
3. Add the repository as a submodule:
   ```sh
   git submodule add https://github.com/shiolabs/nami-lang.git extensions/nami
   ```
4. Add an entry to `extensions.toml`:
   ```toml
   [nami]
   submodule = "extensions/nami"
   path = "editors/zed"
   version = "0.1.0"
   ```
5. Open a pull request following [Zed's publishing guide](https://zed.dev/docs/extensions/developing-extensions).
