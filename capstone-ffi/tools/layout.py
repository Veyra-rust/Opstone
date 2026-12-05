#!/usr/bin/env python3
"""Compare C and Rust sizes, alignments and field offsets on the current target."""
from pathlib import Path
import argparse
import os
import sys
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
    "cs_evm":"pop push fee",
    "cs_bpf":"op_count operands",
    "cs_bpf_op":"type:type_ reg:__bindgen_anon_1 access",
    "bpf_op_mem":"base disp",
    "cs_riscv":"need_effective_addr op_count operands",
    "cs_riscv_op":"type:type_ reg:__bindgen_anon_1",
    "riscv_op_mem":"base disp",
    "cs_mips":"op_count operands",
    "cs_mips_op":"type:type_ reg:__bindgen_anon_1",
    "mips_op_mem":"base disp",
    "cs_tricore":"op_count operands update_flags",
    "cs_tricore_op":"type:type_ reg:__bindgen_anon_1 access",
    "tricore_op_mem":"base disp",
    "cs_sysz":"cc op_count operands",
    "cs_sysz_op":"type:type_ reg:__bindgen_anon_1",
    "sysz_op_mem":"base index length disp",
    "cs_ppc":"bc bh update_cr0 op_count operands",
    "cs_ppc_op":"type:type_ reg:__bindgen_anon_1",
    "ppc_op_mem":"base disp",
    "ppc_op_crx":"scale reg cond",
    "cs_sparc":"cc hint op_count operands",
    "cs_sparc_op":"type:type_ reg:__bindgen_anon_1",
    "sparc_op_mem":"base index disp",
    "cs_tms320c64x":"op_count operands condition funit parallel",
    "cs_tms320c64x_op":"type:type_ reg:__bindgen_anon_1",
    "tms320c64x_op_mem":"base disp unit scaled disptype direction modify",
    "cs_sh":"insn size op_count operands",
    "cs_sh_op":"type:type_ imm:__bindgen_anon_1",
    "sh_op_dsp":"insn operand r cc imm size",
    "sh_op_mem":"address reg disp",
    "cs_m68k":"operands op_size op_count",
    "cs_m68k_op":"imm:__bindgen_anon_1 mem br_disp register_bits type:type_ address_mode",
    "m68k_op_mem":"base_reg index_reg in_base_reg in_disp out_disp disp scale bitfield width offset index_size",
    "m68k_op_br_disp":"disp disp_size",
    "cs_m68k_op_reg_pair":"reg_0 reg_1",
    "m68k_op_size":"type:type_ cpu_size:__bindgen_anon_1",
    "cs_m680x":"flags op_count operands",
    "cs_m680x_op":"type:type_ imm:__bindgen_anon_1 size access",
    "m680x_op_idx":"base_reg offset_reg offset offset_addr offset_bits inc_dec flags",
    "m680x_op_rel":"address offset",
    "m680x_op_ext":"address indirect",
    "cs_xcore":"op_count operands",
    "cs_xcore_op":"type:type_ reg:__bindgen_anon_1",
    "xcore_op_mem":"base index disp direct",
    "cs_wasm":"op_count operands",
    "cs_wasm_op":"type:type_ size brtable:__bindgen_anon_1",
    "cs_wasm_brtable":"length address default_target",
    "cs_mos65xx":"am modifies_flags op_count operands",
    "cs_mos65xx_op":"type:type_ reg:__bindgen_anon_1",
}
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("--rust-target")
p.add_argument("--cflag",action="append",default=[])
args=p.parse_args()
c=['#include <capstone/capstone.h>', '#include <stddef.h>','#include <stdio.h>','int main(void) {']
r=['#![allow(dead_code, non_camel_case_types, non_upper_case_globals)]',
   f'#[path="{(root / "capstone-ffi/src/bindings.rs").as_posix()}"] mod abi;',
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
    win=sys.platform=="win32"
    cexe=t/("c.exe" if win else "c")
    rexe=t/("r.exe" if win else "r")
    cc=os.getenv("CC","cl" if win else "cc")
    compiler=[cc,"/nologo","/std:c11","/I"+str(root/"capstone-ffi/include"),t/"check.c","/Fe:"+str(cexe)] if win else [cc,"-std=c11","-I",root/"capstone-ffi/include",t/"check.c","-o",cexe]
    subprocess.run([*compiler,*args.cflag],cwd=t,check=True)
    target=["--target",args.rust_target] if args.rust_target else []
    subprocess.run([os.getenv("RUSTC","rustc"),"--edition","2021",*target,t/"check.rs","-o",rexe],cwd=t,check=True)
    a=subprocess.check_output([cexe]).splitlines();b=subprocess.check_output([rexe]).splitlines()
    if a!=b:raise SystemExit('Layout mismatch: '+str(set(a)^set(b)))
print(f'{n} size, alignment and field-offset comparisons passed across {len(types)} C types.')
