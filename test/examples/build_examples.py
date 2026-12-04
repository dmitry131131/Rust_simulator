"""Rebuild the Toy1 example files using the repository assembler."""

from pathlib import Path
from struct import Struct, pack
import sys


HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from assemble_toymachine import assemble

HEADER = Struct(">4s8H")


def executable(
    code: bytes,
    *,
    cdata_addr: int = 0,
    cdata: bytes = b"",
    smc_addr: int = 0,
    data_addr: int = 0,
    data: bytes = b"",
) -> bytes:
    header = HEADER.pack(
        b"Toy1", len(code), cdata_addr, len(cdata), smc_addr, data_addr, len(data), 0, 0
    )
    return header + code + cdata + data


def main() -> None:
    code = {
        source.stem: assemble(source.read_text(encoding="utf-8"), opcode_table=True)[HEADER.size:]
        for source in sorted(HERE.glob("*.asm"))
    }
    programs = {name: executable(contents) for name, contents in code.items()}
    for name in ("load_store", "write_cdata", "execute_data"):
        programs[name] = executable(
            code[name], cdata_addr=0x80, cdata=b"\x12\x34",
            data_addr=0x100, data=b"\xAA\x55",
        )
    programs["execute_smc"] = executable(code["execute_smc"], smc_addr=0x80)

    valid = programs["call_return"]
    programs.update({
        "bad_magic": b"Bad!" + valid[4:],
        "short_header": valid[:10],
        "truncated_code": valid[:-1],
        "bad_code_size": executable(b"\x00\x00"),
        "overlapping_sections": executable(code["call_return"], cdata_addr=8),
        "bad_section_order": executable(code["call_return"], cdata_addr=0x100, data_addr=0x80),
        "reserved_opcode": executable(pack(">I", 0xF0000000)),
        "invalid_cmp": executable(pack(">I", 0xB100000C)),
    })

    for name, contents in programs.items():
        (HERE / f"{name}.toy").write_bytes(contents)


if __name__ == "__main__":
    main()
