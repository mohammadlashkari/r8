# r8

An 8-bit CPU emulator based on the book
[*Welcome to the Machine*](https://bitfieldconsulting.com/books/welcome-machine).

## The CPU

- Two 8-bit registers: the accumulator `A`, and `B`
- A zero flag, `Z`, set when an instruction leaves `A` or `B` at zero, or when
  `cmp` finds the register equal to its operand
- A carry flag, `C`, set when `add` carries out of bit 7, cleared when it
  doesn't. `sub` uses it as an inverted borrow: cleared when it borrows, set
  when it doesn't. `cmp` sets it when the register is greater than or equal to
  its operand, and clears it when the register is less. `sec` and `clc` set and
  clear it directly.
- A 16-bit program counter, `PC`
- 64 KiB of memory
- Arithmetic wraps around: `255 + 1` gives `0` (and sets `C`), `0 - 1` gives
  `255`
- Programs load at address 256

## Instructions

Register instructions split the opcode in two: the high nibble is the
instruction kind, the low nibble the register (`a` = 0, `b` = 1). So `inc b` is
`0x31`: kind 3, register 1. `halt`, `sec`, `clc` and the opcodes from `0xF0`
up are whole bytes: their low nibble picks the instruction, not a register.

`add` includes the carry: it adds the operand plus 1 if `C` is set. Run `clc`
before an `add` that should not include a leftover carry.

`sub` includes the borrow: it subtracts the operand, plus 1 more if `C` is
clear. Run `sec` before a `sub` that should not include a leftover borrow.
`cmp` ignores the incoming carry, so it needs no `sec` first.

Branch displacements are signed bytes, counted from the next instruction:
`bne -3` jumps back 3 bytes from the byte after its operand.

| Opcode | Hex  | Instruction | Operation                                            |
|-------:|------|-------------|------------------------------------------------------|
|      0 | 0x00 | `halt`      | Stop the CPU                                         |
|      3 | 0x03 | `sec`       | Set `C`                                              |
|      4 | 0x04 | `clc`       | Clear `C`                                            |
|     16 | 0x10 | `ld a, n`   | Load the next byte into `A`                          |
|     17 | 0x11 | `ld b, n`   | Load the next byte into `B`                          |
|     48 | 0x30 | `inc a`     | Add 1 to `A`                                         |
|     49 | 0x31 | `inc b`     | Add 1 to `B`                                         |
|     64 | 0x40 | `dec a`     | Subtract 1 from `A`                                  |
|     65 | 0x41 | `dec b`     | Subtract 1 from `B`                                  |
|     80 | 0x50 | `add a, n`  | Add the next byte and `C` to `A`; set `C` on carry   |
|     81 | 0x51 | `add b, n`  | Add the next byte and `C` to `B`; set `C` on carry   |
|     96 | 0x60 | `sub a, n`  | Subtract `n` and borrow from `A`; `C` = no borrow    |
|     97 | 0x61 | `sub b, n`  | Subtract `n` and borrow from `B`; `C` = no borrow    |
|    112 | 0x70 | `cmp a, n`  | Set `Z` if `A` = `n`, `C` if `A` >= `n`; `A` kept    |
|    113 | 0x71 | `cmp b, n`  | Set `Z` if `B` = `n`, `C` if `B` >= `n`; `B` kept    |
|    128 | 0x80 | `and a, n`  | Bitwise AND `A` with the next byte; `C` unchanged    |
|    129 | 0x81 | `and b, n`  | Bitwise AND `B` with the next byte; `C` unchanged    |
|    240 | 0xF0 | `bra d`     | Branch `d` bytes (-128 to 127)                       |
|    241 | 0xF1 | `beq d`     | Branch `d` bytes if `Z` is set                       |
|    242 | 0xF2 | `bne d`     | Branch `d` bytes if `Z` is clear                     |
|    243 | 0xF3 | `bcs d`     | Branch `d` bytes if `C` is set                       |
|    244 | 0xF4 | `bcc d`     | Branch `d` bytes if `C` is clear                     |
|    247 | 0xF7 | `jmp nn`    | Jump to address `nn` (next 2 bytes, little-endian)   |
|    249 | 0xF9 | `trap n`    | System call `n`; `trap 32` prints `A` as a character |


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


