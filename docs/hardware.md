# Hardware access

Pointers, fixed addresses, C functions and assembly work like in C. They need an `unsafe` block, so it is easy to see where a mistake could damage memory. Everything else on this page is safe.

## Structs with an exact layout

The fields of a `struct` lie in memory in the order in which they are written, as in C. `@Packed` leaves no gaps between them, and `@Align(16)` starts each one at a multiple of 16 bytes.

```java
@Packed struct Pixel { ubyte red; ubyte green; ubyte blue; }

void main() {
    Pixel p = new Pixel(255, 128, 0);
    print(p, sizeof(Pixel));       // Pixel[red=255, green=128, blue=0] 3
}
```

A struct is a value: `var b = a;` makes a copy.

## Arrays stored in place

`int[] data` refers to an array somewhere else. With a length after the name, the array is stored right there: inside the struct, the object or the variable.

```java
@Packed struct Header {
    byte magic[4] = {0x7f, 'E', 'L', 'F'};
    byte name[8] = "eer";          // the bytes of the text, then zeros
    int offsets[2][3];             // 2 rows of 3
}

void main() {
    Header h = new Header();
    h.offsets[1][2] = 40;
    for (byte b : h.magic) print(b);
    print(h.name.length, sizeof(Header));      // 8 36

    double sums[3];                // without the garbage collector
    sums[0] += 1.5;
    print(sums[0]);
}
```

- The length has to be a constant, such as `16` or a `static final int`.
- Elements start as zero, and an index outside of the array throws an exception, as always.
- Copying the struct copies the array. `a.magic = b.magic;` copies only that.
- `h.magic.clone()` makes an ordinary `byte[]`, for example to pass it on.

## Pointers and devices

`&place` is an address and `*pointer` what is stored there. `pointer.field` also works, without `->`. `volatile` makes the program really read or write each time, which devices need:

```java
struct Timer {
    volatile uint control;
    volatile uint count;
    volatile uint compare[4];
}

void start(Timer* timer) {
    unsafe {
        timer.compare[0] = 1_000;
        timer.control |= 1u << 7;
    }
}

void main() {
    unsafe {
        // On a real board: (Timer*) 0x4000_0000
        Timer* timer = (Timer*) Memory.allocate(sizeof(Timer));
        start(timer);
        print(timer.compare[0], timer.control);
        Memory.free(timer);
    }
}
```

`Memory` has `allocate`, `resize`, `free`, `copy`, `fill` and `compare`. `Atomic` changes numbers that several threads use, and `Cpu` has `cycles()`, `pause()`, `fence()` and more.

## C functions

A `native` function is one written in C. `@Link("m")` names its library and `@Symbol("...")` its name there, if that is different.

```java
@Symbol("strlen") native unsafe ulong length(byte* text);

void main() {
    byte text[16] = "from C";
    unsafe {
        print(length(&text[0]), Memory.text(&text[0]));
    }
}
```

A struct that a C function fills in needs the same fields as in C. `int parts[9]` is the same as in C there too.

## Assembly

`asm` takes the instructions, and then the outputs, inputs and changed registers, as in gcc:

```java
int add(int a, int b) {
    unsafe {
        asm("addl %1, %0" : "+r"(a) : "r"(b));
    }
    return a;
}

void main() { print(add(2, 3)); }
```
