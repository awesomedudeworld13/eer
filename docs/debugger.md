# The debugger

The [extension for VS Code](../editors/vscode/README.md) can stop a program at any line, go through it step by step, and show what your variables hold. Nothing else has to be installed for it, no gdb either.

1. Open the file with `main`.
2. Click to the left of a line number. A red dot appears: a **breakpoint**.
3. Press **F5**, or the 🐞 button at the top right. The program runs in the terminal, so it can also ask for input, and stops before it does what that line says.

| Key | What happens |
|---|---|
| F5 | goes on to the next breakpoint |
| F10 | does this line and stops at the next one |
| F11 | goes into the function or lambda that this line calls |
| Shift+F11 | goes on until this function has ended |
| Shift+F5 | ends the program |

While the program waits, the panel on the left shows the variables of every function that is running. Lists, maps, objects, records and structs open with a click. Holding the mouse over a name in the code shows its value, too. A double click on a number, a `char` or a `boolean` changes it.

## More than stopping

A right click on a breakpoint (Edit Breakpoint) gives you:

- **A condition**: `i == 100`, `player.name == "Ada" && !isDone`, `list.size() > 3`. It only stops when that is true.
- **A number of hits**: `5` for the fifth time, `> 5`, or `% 100` for every hundredth time.
- **A message**: `round {i}: loss {loss}` writes that into the debug console and does not stop at all. That is `print` without changing the program.

**When an exception is thrown** that nobody catches, the program stops there with all variables still in place. Under Breakpoints, you can also let it stop at those that are caught.

The same expressions work in the Watch panel: variables, fields, elements, `size()`, `length()`, `isEmpty()`, `equals(...)`, the methods of records that only return a field, and the operators for numbers, comparisons and text. The debugger does not call other methods.

## Good to know

- Programs run somewhat slower than with `eer run`, so do not measure speed there.
- To show an object, the debugger calls its `toString`. If yours prints something, you will see that.
- When one thread stops, the others stop at their next statement. A thread that sleeps or waits goes on waiting.
- Only code that the program uses exists. A breakpoint in a function that nobody calls stays gray.
- To give arguments to `main`, choose "create a launch.json file" in the Run view, and fill in `"args": ["first", "second"]`.

## For other editors

`eer debug --socket <path> <file> [arguments]` connects to a Unix socket (on Windows, a named pipe like `\\.\pipe\name`) at which the editor listens, and then runs the program. Commands and answers are lines of text; the beginning of [`runtime/debug.c`](../runtime/debug.c) describes them, and [`debugger.js`](../editors/vscode/debugger.js) translates them for the Debug Adapter Protocol. It does not depend on VS Code.
