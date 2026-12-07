# r8

An 8-bit CPU emulator based on the book
[*Welcome to the Machine*](https://bitfieldconsulting.com/books/welcome-machine).

## The CPU

- Two 8-bit registers: the accumulator `A`, and `B`
- A zero flag, `Z`, set when an instruction leaves `A` or `B` at zero, or when
- `cmp` finds the register equal to its operand
- A 16-bit program counter, `PC`
- 64 KiB of memory
- Arithmetic wraps around: `255 + 1` gives `0`, `0 - 1` gives `255`
- Programs load at address 256

## Instructions

| Opcode | Instruction | Operation                                           |
|-------:|-------------|-----------------------------------------------------|
|      0 | `halt`      | Stop the CPU                                        |
|     16 | `ld a, n`   | Load the next byte into `A`                         |
|     17 | `ld b, n`   | Load the next byte into `B`                         |
|     48 | `inc a`     | Add 1 to `A`                                        |
|     49 | `inc b`     | Add 1 to `B`                                        |
|     64 | `dec a`     | Subtract 1 from `A`                                 |
|     65 | `dec b`     | Subtract 1 from `B`                                 |
|     80 | `add a, n`  | Add the next byte to `A`                            |
|     81 | `add b, n`  | Add the next byte to `B`                            |
|    112 | `cmp a, n`  | Set `Z` if `A` equals the next byte; `A` unchanged  |
|    113 | `cmp b, n`  | Set `Z` if `B` equals the next byte; `B` unchanged  |
|    240 | `bra d`     | Branch forward `d` bytes                            |
|    241 | `beq d`     | Branch forward `d` bytes if `Z` is set              |
|    247 | `jmp nn`    | Jump to address `nn` (next 2 bytes, little-endian)  |
|    249 | `trap n`    | System call `n`; `trap 32` prints `A` as a character |


## Usage

Write a program in assembly, one instruction per line. `;` starts a comment.

```asm
; hi.asm: prints H
ld a, 72    ; ASCII H
trap 32     ; print A
halt
```

```sh
# Assemble it to machine code
cargo run --bin asm -- hi.asm > hi.bin

# List machine code as assembly, with each instruction's address in a comment
cargo run --bin disasm -- hi.bin

# Run it
cargo run --bin r8 -- hi.bin

# Step through it: Enter runs one instruction, `g` runs to the end
cargo run --bin r8 -- --monitor hi.bin

# Write raw bytes
cargo run --bin makebin -- bad.bin 16 72 99
```

`asm`, `disasm` and `r8` read stdin when given no file, and `disasm`'s output
is valid `asm` input, so they pipe into each other:

```sh
cargo run --bin asm -- hi.asm | cargo run --bin r8
cargo run --bin asm -- hi.asm | cargo run --bin disasm
cargo run --bin disasm -- hi.bin | cargo run --bin asm > copy.bin
```

The monitor needs a file, because it reads its commands from stdin.


