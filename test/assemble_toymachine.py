#!/usr/bin/env python3
"""Assemble ToyMachine v.1 instructions into a code-only Toy1 executable."""

import argparse
from pathlib import Path
import re
import struct
import sys


CODE_START = 0x0004
PERIPHERAL_START = 0xF000
WORD_SIZE = 4

OPCODES = {
    "ADD": 0x0,
    "SUB": 0x1,
    "MUL": 0x2,
    "MODU": 0x3,
    "DIV": 0x4,
    "DIVU": 0x5,
    "ORNOT": 0x6,
    "AND": 0x7,
    "LSL": 0x8,
    "LSR": 0x9,
    "LD": 0xD,
    "ST": 0xE,
}

# The sample CMP and BRN words conflict with the opcode table.
TABLE_OPCODES = {"ASR": 0xA, "CMP": 0xB, "BRN": 0xC}

CONDITIONS = {
    "EQ": 0x0, "NE": 0x1, "BN": 0x2, "BS": 0x3,
    "LS": 0x4, "GT": 0x5, "GE": 0x6, "LE": 0x7,
    "BL": 0x8, "AB": 0x9, "BE": 0xA, "AE": 0xB,
}

LABEL = re.compile(r"([A-Za-z_][A-Za-z_0-9]*)\s*:")
REGISTER = re.compile(r"[rR]([0-9]|1[0-5])")


class AssemblyError(ValueError):
    """Report invalid assembly source."""


def collect_instructions(source: str) -> tuple[list[tuple[int, str]], dict[str, int]]:
    """Record instruction lines and resolve label addresses."""
    instructions = []
    labels = {}
    address = CODE_START
    for line_number, line in enumerate(source.splitlines(), start=1):
        text = re.split(r"[;#]", line, maxsplit=1)[0].strip()
        label = LABEL.match(text)
        if label:
            name = label.group(1)
            if name in labels:
                raise AssemblyError(f"line {line_number}: duplicate label {name!r}")
            labels[name] = address
            text = text[label.end():].strip()

        if text:
            if address + WORD_SIZE > PERIPHERAL_START:
                raise AssemblyError(f"line {line_number}: code exceeds ToyMachine memory")
            instructions.append((line_number, text))
            address += WORD_SIZE

    if not instructions:
        raise AssemblyError("source contains no instructions")
    return instructions, labels


def parse_register(text: str) -> int:
    match = REGISTER.fullmatch(text)
    if not match:
        raise AssemblyError(f"invalid register {text!r}; expected r0 through r15")
    return int(match.group(1))


def parse_immediate(text: str, mnemonic: str, labels: dict[str, int]) -> int:
    symbols = CONDITIONS if mnemonic == "CMP" else labels
    if mnemonic == "CMP":
        text = text.upper()

    value = symbols.get(text)
    if value is None:
        try:
            value = int(text, 0)
        except ValueError:
            expected = "comparison code" if mnemonic == "CMP" else "integer or defined label"
            raise AssemblyError(f"invalid {expected} {text!r}") from None

    if mnemonic == "CMP":
        if not 0 <= value <= 0xB:
            raise AssemblyError(f"comparison code {value} is reserved or out of range")
    elif not -0x8000 <= value <= 0xFFFF:
        raise AssemblyError(f"immediate {value} does not fit in 16 bits")
    return value & 0xFFFF


def encode_instruction(
    text: str, labels: dict[str, int], opcodes: dict[str, int]
) -> bytes:
    mnemonic, *operand_text = text.split(maxsplit=1)
    mnemonic = mnemonic.upper()
    if mnemonic not in opcodes:
        if mnemonic in TABLE_OPCODES:
            raise AssemblyError(f"{mnemonic} requires --opcode-table due to conflicting PDF examples")
        raise AssemblyError(f"unknown instruction {mnemonic!r}")

    operands = []
    if operand_text:
        operands = [operand.strip() for operand in operand_text[0].split(",")]
    if len(operands) != 4 or not all(operands):
        raise AssemblyError(f"{mnemonic} expects Rd, Rs1, Rs2, imm")

    rd, rs1, rs2 = map(parse_register, operands[:3])
    immediate = parse_immediate(operands[3], mnemonic, labels)
    word = (opcodes[mnemonic] << 28) | (rd << 24) | (rs1 << 20) | (rs2 << 16) | immediate
    return word.to_bytes(WORD_SIZE, "big")


def assemble(source: str, *, opcode_table: bool = False) -> bytes:
    opcodes = OPCODES | TABLE_OPCODES if opcode_table else OPCODES
    instructions, labels = collect_instructions(source)
    code = bytearray()
    for line_number, instruction in instructions:
        try:
            code.extend(encode_instruction(instruction, labels, opcodes))
        except AssemblyError as error:
            raise AssemblyError(f"line {line_number}: {error}") from None

    header = struct.pack(">4sH14x", b"Toy1", len(code))
    return header + code


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="UTF-8 assembly source")
    parser.add_argument("-o", "--output", type=Path, help="output file (default: source with .toy suffix)")
    parser.add_argument(
        "--opcode-table", action="store_true", help="use specification table encodings for ASR, CMP, and BRN"
    )
    args = parser.parse_args()
    output = args.output or args.source.with_suffix(".toy")

    try:
        if output.resolve() == args.source.resolve():
            raise AssemblyError("input and output paths must be different")
        source = args.source.read_text(encoding="utf-8-sig")
        executable = assemble(source, opcode_table=args.opcode_table)
        output.write_bytes(executable)
    except (OSError, UnicodeError, AssemblyError) as error:
        print(f"{args.source}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
