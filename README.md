# zed-argdown

[Argdown](https://argdown.org) language support for the [Zed](https://zed.dev) editor.

## Features

- Syntax highlighting (via Tree-sitter grammar — see note below)
- Diagnostics, hover info, and completions via the official `@argdown/language-server`

The extension automatically downloads `@argdown/language-server` from npm using
Zed's built-in Node.js runtime, so you don't need Node installed yourself.

## Installation (local / dev)

1. **Install Rust and the wasm target:**

   ```sh
   rustup target add wasm32-wasip1
   ```

2. **Clone this repo and open Zed:**

   ```sh
   git clone https://github.com/yourname/zed-argdown
   ```

3. **In Zed**, open the command palette (`Cmd/Ctrl+Shift+P`) and run:

   ```
   zed: install dev extension
   ```

   Point it at the root of this repository.

4. Open any `.ad`, `.adown`, or `.argdown` file — Zed will install the language
   server on first use.

## Tree-sitter grammar

Zed requires a Tree-sitter grammar for every registered language. There is currently
no published `tree-sitter-argdown` package, so `extension.toml` does **not** declare
a grammar entry. This means you get full LSP features (diagnostics, hover, completions)
but no Tree-sitter-powered syntax highlighting.

To add syntax highlighting later:
1. Create / reference a `tree-sitter-argdown` grammar repository.
2. Add to `extension.toml`:
   ```toml
   [grammars.argdown]
   repository = "https://github.com/yourname/tree-sitter-argdown"
   rev = "<commit-sha>"
   ```
3. Add `highlights.scm` (and optionally `indents.scm`, `brackets.scm`) inside
   `languages/argdown/`.

## Publishing to the Zed extension registry

See the [Zed extension docs](https://zed.dev/docs/extensions/developing-extensions)
for how to submit a pull request to `zed-industries/extensions`.
