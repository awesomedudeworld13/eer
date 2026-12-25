# Java programs

Eer's rule is: if it looks like Java, it acts like Java. The programs here check that. Each one is valid Java 21, and the `.out` file next to it is what the real Java printed. Eer compiles the same `.java` file and must print the same text, byte for byte.

There is one folder per topic, from `01_arithmetic` to `12_programs`.

## Recording the output

`record.sh` runs the programs with the real Java and writes the `.out` files. It needs Java 21.

```sh
./record.sh                         # every program
./record.sh 03_strings/split.java   # only this one
```

Never edit an `.out` file by hand.

## The first lines of a program

- `// style: class` is a normal class with `public static void main(String[] args)`.
- `// style: top-level` has methods outside of any class and starts with `void main()`. Java 21 calls this a preview feature, so it runs with `java --enable-preview --source 21 file.java`.
- `// uses: ...` names less common features that the program needs, such as inner classes or wildcards.

## Adding a program

1. Write one file with a `// style:` line at the top. The class with `main` comes first.
2. Print with `System.out`. The output must be the same every time: no input, files, clock or threads.
3. Leave out what Eer does differently on purpose or cannot promise:
   - the order of `HashMap`, `HashSet`, `Map.of` and `Set.of`
   - `==` between strings or between boxed numbers
   - the default `toString` and `hashCode` of objects
   - the size of `char`, which has 32 bits in Eer and 16 in Java
   - all digits of `Math.sin`, `exp`, `log` or `pow` (round them first)
   - reflection, and characters above `\uFFFF`
4. Run `./record.sh` on it, read the output, and commit both files.

`pending.txt` lists the programs that Eer cannot run yet. `cargo test` runs all of them: the others must print the right text, and one that starts to work has to leave the list. `EER_BLESS=1 cargo test java` writes the list anew.
