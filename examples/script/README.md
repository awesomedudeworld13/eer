# A small JavaScript

An interpreter for a large part of JavaScript, in about 2,900 lines:

```
eer run examples/script/run.eer examples/script/programs/shapes.js
eer run examples/script/run.eer
```

Without a file, each line that you type is a program.

It knows `let` and `const`, functions, arrows and closures, classes with `extends` and `super`, patterns such as `const { a, b: [c, ...d] } = x`, `...`, `?.` and `??`, templates, `for of`, `switch`, `try`, and most of what lists, texts, numbers, `Map`, `Set`, `Math`, `Object` and `JSON` can do. `print` takes the place of `console.log`.

| File | What is in it |
|---|---|
| `run.eer` | `main`, and where a mistake is |
| `Token.eer` | takes a script apart |
| `Node.eer` | what a script consists of: a sealed interface with records |
| `Parser.eer` | makes nodes out of the words, and finds out which variables outlive their function |
| `Compiler.eer` | turns each node into a lambda, so nothing has to be looked up while the script runs |
| `Thing.eer` | objects, functions and calls |
| `Script.eer` | what the operators do |
| `Library.eer`, `Lists.eer`, `Texts.eer`, `Numbers.eer`, `Parts.eer` | what every script can use |

Of 6,000 random scripts, 5,999 gave the same output as Node. The other one did not finish, since it makes a text of several gigabytes.

| Seconds, with the start | Here | Node, only its interpreter | Node |
|---|---:|---:|---:|
| `programs/primes.js` | 0.22 | 0.12 | 0.05 |
| `fib(30)` | 0.13 | 0.08 | 0.03 |
| 1 million objects, 3 million rounds of a loop | 0.36 | 0.13 | 0.04 |

What is missing: `var`, labels, `get` and `set`, static fields, private names, generators, `async`, regular expressions, `Symbol`, and dates. An emoji is one character, and not two as in JavaScript. The last digit of `**` can be different.
