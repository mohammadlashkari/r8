# r8

An 8-bit CPU emulator based on the book
[*Welcome to the Machine*](https://bitfieldconsulting.com/books/welcome-machine).

## The CPU

- Two 8-bit registers: the accumulator `A`, and `B`
- A zero flag, `Z`, set when an instruction leaves `A` or `B` at zero, or when
  `cmp` finds `A` equal to its operand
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
|     64 | `dec a`     | Subtract 1 from `A`                                 |
|     80 | `add a, n`  | Add the next byte to `A`                            |
|    112 | `cmp a, n`  | Set `Z` if `A` equals the next byte; `A` unchanged  |
|    240 | `bra d`     | Branch forward `d` bytes                            |
|    241 | `beq d`     | Branch forward `d` bytes if `Z` is set              |
|    247 | `jmp nn`    | Jump to address `nn` (next 2 bytes, little-endian)  |
|    249 | `trap n`    | System call `n`; `trap 32` prints `A` as a character |


## Usage

```sh
# Write a program as bytes: ld a, 72; trap 32; halt
cargo run --bin makebin -- hi.bin 16 72 249 32 0

# List it as assembly
cargo run --bin disasm -- hi.bin

# Step through it: Enter runs one instruction, `g` runs to the end
cargo run --bin r8 -- hi.bin
```


