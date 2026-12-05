#!/usr/bin/env python3
"""Check all EVM opcodes and push truncations using both public C entry points."""
from corpus_client import compare

if __name__ == "__main__":
    raise SystemExit(
        not compare(
            "evm",
            (
                "status",
                "id",
                "size",
                "mnemonic",
                "op_str",
                "bytes",
                "stack_pop",
                "stack_push",
                "static_fee",
                "groups",
                "name",
                "consumed",
                "remaining",
                "next_pc",
            ),
        )
    )
