#!/usr/bin/env python3
"""Time 1,536 instructions drawn from three pinned TC1.6.2 application fixtures."""
import argparse
import re
from iterator_benchmark import measure, WORK

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--rounds", type=int, default=500)
    p.add_argument("--samples", type=int, default=5)
    a = p.parse_args()
    streams = []
    for name in (
        "ADC_Background_Scan_1_KIT_TC275_LK",
        "ADC_Queued_Scan_1_KIT_TC397_TFT",
        "iLLD_TC375_ADS_Bluetooth_RFCOMM",
    ):
        f = WORK / "upstream/suite/MC/TriCore" / (name + ".s.cs")
        lines = re.findall(r"^((?:0x[\da-fA-F]{2},?\s*)+)=", f.read_text(), re.M)
        streams.extend(
            bytes.fromhex("".join(re.findall(r"0x([\da-fA-F]{2})", l)))
            for l in lines[:512]
        )
    assert len(streams) == 1536
    measure(
        "tricore",
        17,
        b"".join(streams),
        len(streams),
        a.rounds,
        a.samples,
        mode_bits=128,
    )
