#!/usr/bin/env python3
"""Run the full MOS65XX opcode and option corpus."""
from corpus_client import compare

if __name__ == "__main__":
    raise SystemExit(
        not compare(
            "mos65xx",
            (
                "status",
                "id",
                "size",
                "mnemonic",
                "op_str",
                "address_mode",
                "modifies_flags",
                "operands",
                "groups",
                "reads",
                "writes",
                "operand_queries",
                "regs_access",
            ),
        )
    )
