#!/usr/bin/env python3
"""Compare stable WebAssembly IDs, operands, groups, text, and cursor state."""
from corpus_client import compare

if __name__ == "__main__":
    raise SystemExit(
        not compare(
            "wasm",
            (
                "status",
                "id",
                "size",
                "mnemonic",
                "op_str",
                "bytes",
                "operands",
                "groups",
                "operand_queries",
                "remaining",
                "next_pc",
            ),
        )
    )
