#!/usr/bin/env python3
"""Compare C and Rust sizes, alignments and field offsets on the current target."""
from pathlib import Path
import os
import subprocess
import tempfile
root=Path(__file__).resolve().parents[2]
types={
    "cs_insn":"id address size bytes mnemonic op_str detail",
    "cs_detail":"regs_read regs_read_count regs_write regs_write_count groups groups_count writeback arm64:__bindgen_anon_1",
    "cs_opt_mnem":"id mnemonic",
    "cs_opt_skipdata":"mnemonic callback user_data",
    "cs_arm64":"cc update_flags writeback post_index op_count operands",
    "cs_arm64_op":"vector_index vas shift ext type:type_ svcr reg:__bindgen_anon_1 access",
    "arm64_op_mem":"base index disp",
    "cs_arm":"usermode vector_size vector_data cps_mode cps_flag cc update_flags writeback post_index mem_barrier op_count operands",
    "cs_arm_op":"vector_index shift type:type_ reg:__bindgen_anon_1 subtracted access neon_lane",
    "arm_op_mem":"base index scale disp lshift",
    "cs_x86":"prefix opcode rex addr_size modrm sib disp sib_index sib_scale sib_base xop_cc sse_cc avx_cc avx_sae avx_rm eflags:__bindgen_anon_1 op_count operands encoding",
    "cs_x86_op":"type:type_ reg:__bindgen_anon_1 size access avx_bcast avx_zero_opmask",
    "cs_x86_encoding":"modrm_offset disp_offset disp_size imm_offset imm_size",
    "x86_op_mem":"segment base index scale disp",
    "cs_xcore":"op_count operands",
    "cs_xcore_op":"type:type_ reg:__bindgen_anon_1",
    "xcore_op_mem":"base index disp direct",
    "cs_wasm":"op_count operands",
    "cs_wasm_op":"type:type_ size brtable:__bindgen_anon_1",
    "cs_wasm_brtable":"length address default_target",
    "cs_mos65xx":"am modifies_flags op_count operands",
    "cs_mos65xx_op":"type:type_ reg:__bindgen_anon_1",
}
c=['#include <capstone/capstone.h>', '#include <stddef.h>','#include <stdio.h>','int main(void) {']
r=['#![allow(dead_code, non_camel_case_types, non_upper_case_globals)]',
   f'#[path="{root}/capstone-ffi/src/bindings.rs"] mod abi;',
   'use std::mem::{size_of,align_of,offset_of}; use abi::*;', 'fn main() {']
n=0
for ty,fields in types.items():
    for k,ce,re in [('size',f'sizeof({ty})',f'size_of::<{ty}>()'),('align',f'_Alignof({ty})',f'align_of::<{ty}>()')]+[
        (f.split(':')[0],f'offsetof({ty},{f.split(":")[0]})',f'offset_of!({ty},{f.split(":")[-1]})') for f in fields.split()]:
        n+=1
        c.append(f'printf("{ty}.{k} %zu\\n",{ce});')
        r.append(f'println!("{ty}.{k} {{}}",{re});')
with tempfile.TemporaryDirectory() as tmp:
    t=Path(tmp);(t/'check.c').write_text('\n'.join(c+['}']));(t/'check.rs').write_text('\n'.join(r+['}']))
    subprocess.run([os.getenv('CC','cc'),'-std=c11','-I',root/'capstone-ffi/include',t/'check.c','-o',t/'c'],check=True)
    subprocess.run([os.getenv('RUSTC','rustc'),'--edition','2021',t/'check.rs','-o',t/'r'],check=True)
    a=subprocess.check_output([t/'c']);b=subprocess.check_output([t/'r'])
    if a!=b:raise SystemExit('Layout mismatch: '+str(set(a.splitlines())^set(b.splitlines())))
print(f'{n} size, alignment and field-offset comparisons passed across {len(types)} C types.')
