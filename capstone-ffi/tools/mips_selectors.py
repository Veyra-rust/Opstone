"""Recover bit patterns reaching individual leaves in the pinned 5.0.9 MIPS tables."""

import re
from functools import lru_cache


@lru_cache(maxsize=1)
def leaf_inputs(path, jump_bytes=2):
    text = re.sub(r"/\* 0x[0-9a-fA-F]+ \*/", "", path.read_text())
    output = {}
    for name, table in re.findall(r"DecoderTable(\w+)\[\] = \{(.*?)\};", text, re.S):
        ops = {}
        for off, op, data in re.findall(
            r"/\*\s*(\d+)\s*\*/\s*MCD_OPC_(\w+),([^/\n]*)", table
        ):
            off = int(off)
            args = [int(v) for s in data.split(",") if (v := s.strip())]
            pos = off + 1 + len(args)
            ops[off] = (op, args, pos)
        seen = set()
        words = set()
        pending = [(0, 0, 0, 0, 0)]
        while pending:
            state = pending.pop()
            if state in seen:
                continue
            seen.add(state)
            pc, mask, value, shift, width = state
            op, args, end = ops[pc]
            if op == "ExtractField":
                pending.append((end, mask, value, *args))
            elif op in ("CheckField", "CheckPredicate", "FilterValue"):
                skip = int.from_bytes(bytes(args[-jump_bytes:]), "little")
                pending.append((end + skip, mask, value, shift, width))
                if op == "CheckPredicate":
                    pending.append((end, mask, value, shift, width))
                    continue
                start, count = (shift, width) if op == "FilterValue" else args[:2]
                encoded = args[:-jump_bytes] if op == "FilterValue" else args[2:-jump_bytes]
                immediate = sum((b & 127) << (7 * i) for i, b in enumerate(encoded))
                m = ((1 << count) - 1) << start
                v = immediate << start
                if (value ^ v) & (mask & m) == 0:
                    pending.append((end, mask | m, value | v, shift, width))
            elif op == "SoftFail":
                pending.append((end, mask, value, shift, width))
            elif op in ("Decode", "TryDecode"):
                if op == "TryDecode":
                    skip = int.from_bytes(bytes(args[-jump_bytes:]), "little")
                    pending.append((end + skip, mask, value, shift, width))
                for varied in (0, 0x012A5500, 0xA5193799, 0xFFFFFFFF):
                    words.add(value | (varied & ~mask))
            elif op != "Fail":
                raise ValueError(op)
        output[name] = sorted(words)
    return output
