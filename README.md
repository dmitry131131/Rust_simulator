# ToyMachine Simulator

A functional simulator for ToyMachine, written in Rust.

## Build and run

Run these commands from the repository root.

```bash
cargo build --release
python3 test/assemble_toymachine.py --opcode-table test/sum.asm -o sum.toy
cargo run --release -- sum.toy
```

## ISA quick reference

The assembly syntax is `OP rd, rs1, rs2, imm`. The registers `r0` through `r15` and the immediate `imm` are 16 bits wide. `r0` always reads as zero. The assembler supports labels such as `label:` and comments starting with `;` or `#`. Instructions are 4 bytes wide and big-endian. Execution starts at `0x0004`.

For arithmetic, logic, and shifts, `a = Rs1` and `b = Rs2 OR imm`, where `Rs1` and `Rs2` are register values. Results wrap to 16 bits.

| Instructions | Behavior |
|---|---|
| `ADD`, `SUB`, `MUL` | `a + b`, `a - b`, `a * b` |
| `DIV`, `DIVU`, `MODU` | Signed division, unsigned division, and unsigned remainder |
| `ORNOT`, `AND` | `a OR (NOT b)`, `a AND b` |
| `LSL`, `LSR`, `ASR` | Left shift, logical right shift, and arithmetic right shift. The shift count is `b % 16`. |
| `CMP` | Compares `Rs1` and `Rs2` using the condition in `imm`. Writes `0` if true and `1` if false. |
| `BRN` | Writes `pc + 4` to `rd`. When `Rs1 = 0`, branches to the absolute address `Rs2 OR imm`. A taken branch to an unaligned address halts the program. |
| `LD`, `ST` | Load 16 bits into `rd` or store 16 bits from `rd` at `Rs1 + Rs2 + imm`, with 16-bit address wraparound. |

`CMP` conditions are `EQ`/`NE` for equality and inequality, and `BN`/`BS` for a zero or nonzero `Rs1 AND Rs2`. Signed comparisons are `LS` (<), `GT` (>), `GE` (≥), and `LE` (≤). Unsigned comparisons are `BL` (<), `AB` (>), `BE` (≤), and `AE` (≥). Use `BRN r0, r0, r0, 1` to halt.

Memory permissions are CODE `R/X`, CDATA `R`, SMC `R/W/X`, and DATA and MEM `R/W`. The assembler produces a `Toy1` executable with a code section. See the [examples](test/examples/README.md) for data and SMC layouts and the [specification](docs/ToyMachineSim.pdf) for the full format.
