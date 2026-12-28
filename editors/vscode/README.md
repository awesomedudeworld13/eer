# Eer for VS Code

- **Colors** for `.eer` files.
- **Mistakes while you type**, with the compiler's own explanations. Nothing has to be saved for this, and mistakes in other files of the program are shown there. Where the message says "did you mean", the light bulb (Ctrl+.) corrects it.
- **Suggestions while you type**: after `players.`, everything a list can do, with the right types even inside lambdas. After `new XGBoost(`, all of its settings with their usual values.
- **Explanations** when you hold the mouse over a name: its type and the comment above its declaration. Ctrl+click jumps there. While you write a call, you see what goes into it.
- **Find all uses** of a name with Shift+F12, and **change it everywhere** with F2: in all files, in the classes that override a method, and in named arguments such as `size = 3`. Other things that happen to have the same name stay as they are. If the new name would break something or change what the program does, you are told why instead.
- **Run** with the ▷ button at the top right, or with Ctrl+F5. "Eer: Build Executable" is in the command palette.
- **Debugger**: click to the left of a line to set a breakpoint, and press F5 or the 🐞 button. Step through the program, look at your variables, and change numbers while it waits. A right click gives a breakpoint a condition such as `i == 100`, or a message such as `total is {total}` to print instead of stopping. [More about it](https://github.com/awesomedudeworld13/eer/blob/main/docs/debugger.md).
- **Short forms** such as `main`, `fori`, `train`, `fetch` and `serve`, which turn into code when you press Tab.

It needs the program `eer`; see [how to install it](https://github.com/awesomedudeworld13/eer#install). It runs on Linux and Windows; only the debugger does not work on Windows yet, except [in WSL](https://code.visualstudio.com/docs/remote/wsl).

## Settings

| | |
|---|---|
| `eer.path` | Where the program `eer` is, if it is neither on the PATH nor where the installer puts it |
| `eer.checkWhileTyping` | Turn it off to look for mistakes only when you save |

## Working on this extension

There is no build step. `npm install`, then `npm test` checks the colors and tries everything in a real VS Code (it needs `eer`, by default `target/release/eer` of this repository). `npm run package` makes `eer.vsix`.
