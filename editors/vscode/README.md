# Eer for VS Code

- **Colors** for `.eer` files.
- **Mistakes while you type**, with the compiler's own explanations. Nothing has to be saved for this, and mistakes in other files of the program are shown there. Where the message says "did you mean", the light bulb (Ctrl+.) corrects it.
- **Run** with the ▷ button at the top right, or with Ctrl+F5. "Eer: Build Executable" is in the command palette.
- **Short forms** such as `main`, `fori`, `train`, `fetch` and `serve`, which turn into code when you press Tab.

It needs the program `eer`; see [how to install it](https://github.com/awesomedudeworld13/eer#install). On Windows, open your folder [in WSL](https://code.visualstudio.com/docs/remote/wsl), because Eer runs on Linux.

## Settings

| | |
|---|---|
| `eer.path` | Where the program `eer` is, if it is neither on the PATH nor in `~/.local/bin` |
| `eer.checkWhileTyping` | Turn it off to look for mistakes only when you save |

## Working on this extension

There is no build step. `npm install`, then `npm test` checks the colors and tries everything in a real VS Code (it needs `eer`, by default `target/release/eer` of this repository). `npm run package` makes `eer.vsix`.
