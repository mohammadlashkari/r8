# r8

An 8-bit CPU emulator based on the book
[*Welcome to the Machine*](https://bitfieldconsulting.com/books/welcome-machine).

## The CPU

- One 8-bit register, the accumulator `A`
- A zero flag, `Z`, set when the accumulator is zero
- A 16-bit program counter, `PC`
- 64 KiB of memory
- Arithmetic wraps around: `255 + 1` gives `0`, `0 - 1` gives `255`

## Instructions

| Opcode | Instruction | Operation                                           |
|-------:|-------------|-----------------------------------------------------|
|      0 | `halt`      | Stop the CPU                                        |
|     16 | `ld a, n`   | Load the next byte into `A`                         |
|     48 | `inc a`     | Add 1 to `A`                                        |
|     64 | `dec a`     | Subtract 1 from `A`                                 |
|     80 | `add a, n`  | Add the next byte to `A`                            |
|    240 | `bra d`     | Branch forward `d` bytes                            |
|    241 | `beq d`     | Branch forward `d` bytes if `Z` is set              |
|    247 | `jmp nn`    | Jump to address `nn` (next 2 bytes, little-endian)  |


