// Generated from Capstone 5.0.9 by tools/stable/gen_m68k.py. See NOTICE.

use super::State;
use super::data::constants::*;
const g_3bit_qdata_table: &[i64] = &[8, 1, 2, 3, 4, 5, 6, 7];
const g_5bit_data_table: &[i64] = &[
	32,  1,  2,  3,  4,  5,  6,  7,  8,  9, 10, 11, 12, 13, 14, 15,
	16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31
];
const s_branch_lut: &[i64] = &[
	M68K_INS_INVALID, M68K_INS_INVALID, M68K_INS_BHI, M68K_INS_BLS,
	M68K_INS_BCC, M68K_INS_BCS, M68K_INS_BNE, M68K_INS_BEQ,
	M68K_INS_BVC, M68K_INS_BVS, M68K_INS_BPL, M68K_INS_BMI,
	M68K_INS_BGE, M68K_INS_BLT, M68K_INS_BGT, M68K_INS_BLE,
];
const s_dbcc_lut: &[i64] = &[
	M68K_INS_DBT, M68K_INS_DBF, M68K_INS_DBHI, M68K_INS_DBLS,
	M68K_INS_DBCC, M68K_INS_DBCS, M68K_INS_DBNE, M68K_INS_DBEQ,
	M68K_INS_DBVC, M68K_INS_DBVS, M68K_INS_DBPL, M68K_INS_DBMI,
	M68K_INS_DBGE, M68K_INS_DBLT, M68K_INS_DBGT, M68K_INS_DBLE,
];
const s_scc_lut: &[i64] = &[
	M68K_INS_ST, M68K_INS_SF, M68K_INS_SHI, M68K_INS_SLS,
	M68K_INS_SCC, M68K_INS_SCS, M68K_INS_SNE, M68K_INS_SEQ,
	M68K_INS_SVC, M68K_INS_SVS, M68K_INS_SPL, M68K_INS_SMI,
	M68K_INS_SGE, M68K_INS_SLT, M68K_INS_SGT, M68K_INS_SLE,
];
const s_trap_lut: &[i64] = &[
	M68K_INS_TRAPT, M68K_INS_TRAPF, M68K_INS_TRAPHI, M68K_INS_TRAPLS,
	M68K_INS_TRAPCC, M68K_INS_TRAPCS, M68K_INS_TRAPNE, M68K_INS_TRAPEQ,
	M68K_INS_TRAPVC, M68K_INS_TRAPVS, M68K_INS_TRAPPL, M68K_INS_TRAPMI,
	M68K_INS_TRAPGE, M68K_INS_TRAPLT, M68K_INS_TRAPGT, M68K_INS_TRAPLE,
];
impl State<'_> {
fn get_with_index_address_mode(&mut self,op:i64,instruction:i64,size:i64,is_pc:i64){
let mut extension:i64 = ((self.read(16)) as u32 as i64);
self.ops[op as usize].address_mode = M68K_AM_AREGI_INDEX_BASE_DISP;
if (((extension) & (0x00000100)))!=0 {
let mut preindex:i64;
let mut postindex:i64;
self.ops[op as usize].mem.base_reg = M68K_REG_INVALID;
self.ops[op as usize].mem.index_reg = M68K_REG_INVALID;
self.ops[op as usize].mem.in_disp = (if i64::from((((extension) & (0x30))) > (0x10))!=0 { (if i64::from((((extension) & (0x30))) == (0x30))!=0 { self.read(32) } else { self.read(16) }) } else { 0 });
self.ops[op as usize].mem.out_disp = (if i64::from(((i64::from((((extension) & (3))) > (1)))!=0) && ((i64::from((((extension) & (0x47))) < (0x44)))!=0))!=0 { (if i64::from(((i64::from((((extension) & (3))) == (3)))!=0) && ((i64::from((((extension) & (0x47))) < (0x44)))!=0))!=0 { self.read(32) } else { self.read(16) }) } else { 0 });
if (i64::from((((extension) & (0x00000080)))==0))!=0 {
if (is_pc)!=0 {
self.ops[op as usize].mem.base_reg = M68K_REG_PC;
} else {
self.ops[op as usize].mem.base_reg = ((M68K_REG_A0) + (((instruction) & (7))));
}
}
if (i64::from((((extension) & (0x00000040)))==0))!=0 {
if (((extension) & (0x00008000)))!=0 {
self.ops[op as usize].mem.index_reg = ((M68K_REG_A0) + (((((extension) >> (12))) & (7))));
} else {
self.ops[op as usize].mem.index_reg = ((M68K_REG_D0) + (((((extension) >> (12))) & (7))));
}
self.ops[op as usize].mem.index_size = (if ((extension) & (0x00000800))!=0 { 1 } else { 0 });
if (((((extension) >> (9))) & (3)))!=0 {
self.ops[op as usize].mem.scale = ((1) << (((((extension) >> (9))) & (3))));
}
}
preindex = i64::from(((i64::from((((extension) & (7))) > (0)))!=0) && ((i64::from((((extension) & (7))) < (4)))!=0));
postindex = i64::from((((extension) & (7))) > (4));
if (preindex)!=0 {
self.ops[op as usize].address_mode = (if is_pc!=0 { M68K_AM_PC_MEMI_PRE_INDEX } else { M68K_AM_MEMI_PRE_INDEX });
} else {if (postindex)!=0 {
self.ops[op as usize].address_mode = (if is_pc!=0 { M68K_AM_PC_MEMI_POST_INDEX } else { M68K_AM_MEMI_POST_INDEX });
}}
return;
}
self.ops[op as usize].mem.index_reg = (((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7))));
self.ops[op as usize].mem.index_size = (if ((extension) & (0x00000800))!=0 { 1 } else { 0 });
if (i64::from((((extension) & (0xff))) == (0)))!=0 {
if (is_pc)!=0 {
self.ops[op as usize].mem.base_reg = M68K_REG_PC;
self.ops[op as usize].address_mode = M68K_AM_PCI_INDEX_BASE_DISP;
} else {
self.ops[op as usize].mem.base_reg = ((M68K_REG_A0) + (((instruction) & (7))));
}
} else {
if (is_pc)!=0 {
self.ops[op as usize].mem.base_reg = M68K_REG_PC;
self.ops[op as usize].address_mode = M68K_AM_PCI_INDEX_8_BIT_DISP;
} else {
self.ops[op as usize].mem.base_reg = ((M68K_REG_A0) + (((instruction) & (7))));
self.ops[op as usize].address_mode = M68K_AM_AREGI_INDEX_8_BIT_DISP;
}
self.ops[op as usize].mem.disp = ((((extension) & (0xff))) as i8 as i64);
}
if (((((extension) >> (9))) & (3)))!=0 {
self.ops[op as usize].mem.scale = ((1) << (((((extension) >> (9))) & (3))));
}
}
fn get_ea_mode_op(&mut self,op:i64,instruction:i64,size:i64){
self.ops[op as usize].kind = M68K_OP_MEM;
match ((instruction) & (0x3f)){
0x00 | 0x01 | 0x02 | 0x03 | 0x04 | 0x05 | 0x06 | 0x07 => {self.ops[op as usize].address_mode = M68K_AM_REG_DIRECT_DATA;self.ops[op as usize].set_reg(((M68K_REG_D0) + (((instruction) & (7)))));self.ops[op as usize].kind = M68K_OP_REG;},
0x08 | 0x09 | 0x0a | 0x0b | 0x0c | 0x0d | 0x0e | 0x0f => {self.ops[op as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;self.ops[op as usize].set_reg(((M68K_REG_A0) + (((instruction) & (7)))));self.ops[op as usize].kind = M68K_OP_REG;},
0x10 | 0x11 | 0x12 | 0x13 | 0x14 | 0x15 | 0x16 | 0x17 => {self.ops[op as usize].address_mode = M68K_AM_REGI_ADDR;self.ops[op as usize].set_reg(((M68K_REG_A0) + (((instruction) & (7)))));},
0x18 | 0x19 | 0x1a | 0x1b | 0x1c | 0x1d | 0x1e | 0x1f => {self.ops[op as usize].address_mode = M68K_AM_REGI_ADDR_POST_INC;self.ops[op as usize].set_reg(((M68K_REG_A0) + (((instruction) & (7)))));},
0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25 | 0x26 | 0x27 => {self.ops[op as usize].address_mode = M68K_AM_REGI_ADDR_PRE_DEC;self.ops[op as usize].set_reg(((M68K_REG_A0) + (((instruction) & (7)))));},
0x28 | 0x29 | 0x2a | 0x2b | 0x2c | 0x2d | 0x2e | 0x2f => {self.ops[op as usize].address_mode = M68K_AM_REGI_ADDR_DISP;self.ops[op as usize].mem.base_reg = ((M68K_REG_A0) + (((instruction) & (7))));self.ops[op as usize].mem.disp = ((self.read(16)) as i16 as i64);},
0x30 | 0x31 | 0x32 | 0x33 | 0x34 | 0x35 | 0x36 | 0x37 => {self.get_with_index_address_mode(op,((instruction) as u32 as i64),((size) as u32 as i64),0);},
0x38 => {self.ops[op as usize].address_mode = M68K_AM_ABSOLUTE_DATA_SHORT;self.ops[op as usize].payload = self.read(16);},
0x39 => {self.ops[op as usize].address_mode = M68K_AM_ABSOLUTE_DATA_LONG;self.ops[op as usize].payload = self.read(32);},
0x3a => {self.ops[op as usize].address_mode = M68K_AM_PCI_DISP;self.ops[op as usize].mem.disp = ((self.read(16)) as i16 as i64);},
0x3b => {self.get_with_index_address_mode(op,((instruction) as u32 as i64),((size) as u32 as i64),1);},
0x3c => {self.ops[op as usize].address_mode = M68K_AM_IMMEDIATE;self.ops[op as usize].kind = M68K_OP_IMM;if (i64::from((size) == (1)))!=0 {self.ops[op as usize].payload = ((self.read(8)) & (0xff));} else {if (i64::from((size) == (2)))!=0 {self.ops[op as usize].payload = ((self.read(16)) & (0xffff));} else {if (i64::from((size) == (4)))!=0 {self.ops[op as usize].payload = self.read(32);} else {self.ops[op as usize].payload = self.read(64);}}}},
_ => {},
}
}
fn build_re_gen_1(&mut self,isDreg:i64,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
if (isDreg)!=0 {
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
} else {
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
}
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_re_1(&mut self,opcode:i64,size:i64){
self.build_re_gen_1(1,((opcode) as i32 as i64),((size) as u8 as i64));
}
fn build_er_gen_1(&mut self,isDreg:i64,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
if (isDreg)!=0 {
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
} else {
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
}
}
fn build_rr(&mut self,opcode:i64,size:i64,imm:i64){
let mut op0:i64;
let mut op1:i64;
let mut op2:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
op2 = 2;
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
if (i64::from((imm) > (0)))!=0 {
self.op_count = 3;
self.ops[op2 as usize].kind = M68K_OP_IMM;
self.ops[op2 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op2 as usize].payload = imm;
}
}
fn build_r(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
}
fn build_imm_ea(&mut self,opcode:i64,size:i64,imm:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].payload = imm;
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_3bit_d(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].payload = g_3bit_qdata_table[(((((self.ir) >> (9))) & (7))) as usize];
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
}
fn build_3bit_ea(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].payload = g_3bit_qdata_table[(((((self.ir) >> (9))) & (7))) as usize];
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_mm(&mut self,opcode:i64,size:i64,imm:i64){
let mut op0:i64;
let mut op1:i64;
let mut op2:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
op2 = 2;
self.ops[op0 as usize].address_mode = M68K_AM_REGI_ADDR_PRE_DEC;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REGI_ADDR_PRE_DEC;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
if (i64::from((imm) > (0)))!=0 {
self.op_count = 3;
self.ops[op2 as usize].kind = M68K_OP_IMM;
self.ops[op2 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op2 as usize].payload = imm;
}
}
fn build_ea(&mut self,opcode:i64,size:i64){
self.init(opcode,1,size);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_ea_a(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
}
fn build_ea_ea(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
self.get_ea_mode_op(op1,((((((((self.ir) >> (9))) & (7))) | (((((self.ir) >> (3))) & (0x38))))) as u32 as i64),((size) as u32 as i64));
}
fn build_pi_pi(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_REGI_ADDR_POST_INC;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REGI_ADDR_POST_INC;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
}
fn build_imm_special_reg(&mut self,opcode:i64,imm:i64,size:i64,reg:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].payload = imm;
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(reg);
}
fn build_relative_branch(&mut self,opcode:i64,size:i64,displacement:i64){
let mut op:i64;
self.init(opcode,1,size);
op = 0;
self.ops[op as usize].kind = M68K_OP_BR_DISP;
self.ops[op as usize].address_mode = M68K_AM_BRANCH_DISPLACEMENT;
self.ops[op as usize].branch.disp = displacement;
self.ops[op as usize].branch.disp_size = size;
self.groups.push((M68K_GRP_JUMP) as u8);
self.groups.push((M68K_GRP_BRANCH_RELATIVE) as u8);
}
fn build_absolute_jump_with_immediate(&mut self,opcode:i64,size:i64,immediate:i64){
let mut op:i64;
self.init(opcode,1,size);
op = 0;
self.ops[op as usize].kind = M68K_OP_IMM;
self.ops[op as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op as usize].payload = immediate;
self.groups.push((M68K_GRP_JUMP) as u8);
}
fn build_bcc(&mut self,size:i64,displacement:i64){
self.build_relative_branch(((s_branch_lut[(((((self.ir) >> (8))) & (0xf))) as usize]) as i32 as i64),((size) as i32 as i64),((displacement) as i32 as i64));
}
fn build_trap(&mut self,size:i64,immediate:i64){
self.build_absolute_jump_with_immediate(((s_trap_lut[(((((self.ir) >> (8))) & (0xf))) as usize]) as i32 as i64),((size) as i32 as i64),((immediate) as i32 as i64));
}
fn build_dbxx(&mut self,opcode:i64,size:i64,displacement:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
self.ops[op1 as usize].kind = M68K_OP_BR_DISP;
self.ops[op1 as usize].address_mode = M68K_AM_BRANCH_DISPLACEMENT;
self.ops[op1 as usize].branch.disp = displacement;
self.ops[op1 as usize].branch.disp_size = M68K_OP_BR_DISP_SIZE_LONG;
self.groups.push((M68K_GRP_JUMP) as u8);
self.groups.push((M68K_GRP_BRANCH_RELATIVE) as u8);
}
fn build_dbcc(&mut self,size:i64,displacement:i64){
self.build_dbxx(((s_dbcc_lut[(((((self.ir) >> (8))) & (0xf))) as usize]) as i32 as i64),((size) as i32 as i64),((displacement) as i32 as i64));
}
fn build_d_d_ea(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
let mut op2:i64;
let mut extension:i64 = ((self.read(16)) as u32 as i64);
self.init(opcode,3,size);
op0 = 0;
op1 = 1;
op2 = 2;
self.ops[op0 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((extension) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((extension) >> (6))) & (7)))));
self.get_ea_mode_op(op2,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_bitfield_ins(&mut self,opcode:i64,has_d_arg:i64){
let mut offset:i64;
let mut width:i64;
let mut op_ea:i64;
let mut op1:i64;
self.init(opcode,1,0);
let mut extension:i64 = ((self.read(16)) as u32 as i64);
op_ea = 0;
op1 = 1;
if (((extension) & (0x00000800)))!=0 {offset = ((((extension) >> (6))) & (7));} else {offset = ((((extension) >> (6))) & (31));}
if (((extension) & (0x00000020)))!=0 {width = ((extension) & (7));} else {width = ((g_5bit_data_table[(((extension) & (31))) as usize]) as u8 as i64);}
if (has_d_arg)!=0 {
self.op_count = 2;
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((extension) >> (12))) & (7)))));
}
self.get_ea_mode_op(op_ea,((self.ir) as u32 as i64),((1) as u32 as i64));
self.ops[op_ea as usize].mem.bitfield = 1;
self.ops[op_ea as usize].mem.width = width;
self.ops[op_ea as usize].mem.offset = offset;
}
fn build_d(&mut self,opcode:i64,size:i64){
self.init(opcode,1,size);
let mut op:i64;
op = 0;
self.ops[op as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
}
fn build_movem_re(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_REG_BITS;
self.ops[op0 as usize].register_bits = self.read(16);
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((size) as u32 as i64));
if (i64::from((self.ops[op1 as usize].address_mode) == (M68K_AM_REGI_ADDR_PRE_DEC)))!=0 {self.ops[op0 as usize].register_bits = i64::from((self.ops[op0 as usize].register_bits as u16).reverse_bits());}
}
fn build_movem_er(&mut self,opcode:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(opcode,2,size);
op0 = 0;
op1 = 1;
self.ops[op1 as usize].kind = M68K_OP_REG_BITS;
self.ops[op1 as usize].register_bits = self.read(16);
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
}
fn build_imm(&mut self,opcode:i64,data:i64){
let mut op:i64;
self.init(opcode,1,0);
self.id = opcode;
op = 0;
self.ops[op as usize].kind = M68K_OP_IMM;
self.ops[op as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op as usize].payload = data;
}
fn build_illegal(&mut self,data:i64){
self.build_imm(((M68K_INS_ILLEGAL) as i32 as i64),((data) as i32 as i64));
}
fn build_invalid(&mut self,data:i64){
self.build_imm(((M68K_INS_INVALID) as i32 as i64),((data) as i32 as i64));
}
fn build_cas2(&mut self,size:i64){
let mut word3:i64;
let mut extension:i64;
let mut op0:i64;
let mut op1:i64;
let mut op2:i64;
self.init(M68K_INS_CAS2,3,size);
let mut reg_0:i64;
let mut reg_1:i64;
word3 = ((self.peek(32)) & (0xffff));
if (i64::from((i64::from(self.valid(word3)))==0))!=0 {return;}
op0 = 0;
op1 = 1;
op2 = 2;
extension = self.read(32);
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].kind = M68K_OP_REG_PAIR;
self.ops[op0 as usize].set_reg(((((((extension) >> (16))) & (7))) + (M68K_REG_D0)));
self.ops[op0 as usize].set_second(((((extension) & (7))) + (M68K_REG_D0)));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].kind = M68K_OP_REG_PAIR;
self.ops[op1 as usize].set_reg(((((((extension) >> (22))) & (7))) + (M68K_REG_D0)));
self.ops[op1 as usize].set_second(((((((extension) >> (6))) & (7))) + (M68K_REG_D0)));
reg_0 = ((((extension) >> (28))) & (7));
reg_1 = ((((extension) >> (12))) & (7));
self.ops[op2 as usize].address_mode = M68K_AM_NONE;
self.ops[op2 as usize].kind = M68K_OP_REG_PAIR;
self.ops[op2 as usize].set_reg(((((reg_0) + ((if ((extension) & (0x80000000))!=0 { 8 } else { 0 })))) + (M68K_REG_D0)));
self.ops[op2 as usize].set_second(((((reg_1) + ((if ((extension) & (0x00008000))!=0 { 8 } else { 0 })))) + (M68K_REG_D0)));
}
fn build_chk2_cmp2(&mut self,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_CHK2,2,size);
let mut extension:i64 = ((self.read(16)) as u32 as i64);
if (((extension) & (0x00000800)))!=0 {self.id = M68K_INS_CHK2;} else {self.id = M68K_INS_CMP2;}
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].kind = M68K_OP_REG;
self.ops[op1 as usize].set_reg((((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7)))));
}
fn build_move16(&mut self,data:[i64;2],modes:[i64;2]){
self.init(M68K_INS_MOVE16,2,0);
let mut i:i64;
for i in 0..2 {
let mut op:i64 = i;
let mut d:i64 = ((data[(i) as usize]) as i32 as i64);
let mut m:i64 = ((modes[(i) as usize]) as i32 as i64);
self.ops[op as usize].kind = M68K_OP_MEM;
if (i64::from(((i64::from((m) == (M68K_AM_REGI_ADDR_POST_INC)))!=0) || ((i64::from((m) == (M68K_AM_REG_DIRECT_ADDR)))!=0)))!=0 {
self.ops[op as usize].address_mode = m;
self.ops[op as usize].set_reg(((M68K_REG_A0) + (d)));
} else {
self.ops[op as usize].address_mode = m;
self.ops[op as usize].payload = d;
}
}
}
fn build_link(&mut self,disp:i64,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_LINK,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op1 as usize].kind = M68K_OP_IMM;
self.ops[op1 as usize].payload = disp;
}
fn build_cpush_cinv(&mut self,op_offset:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_INVALID,2,0);
match ((((self.ir) >> (3))) & (3)){
0 => {self.d68000_invalid();return;},
1 => {self.id = ((op_offset) + (0));},
2 => {self.id = ((op_offset) + (1));},
3 => {self.op_count = 1;self.id = ((op_offset) + (2));},
_ => (),
}
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].payload = ((((self.ir) >> (6))) & (3));
self.ops[op1 as usize].kind = M68K_OP_MEM;
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;
self.ops[op1 as usize].payload = ((M68K_REG_A0) + (((self.ir) & (7))));
}
fn build_movep_re(&mut self,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVEP,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_REGI_ADDR_DISP;
self.ops[op1 as usize].kind = M68K_OP_MEM;
self.ops[op1 as usize].mem.base_reg = ((M68K_REG_A0) + (((self.ir) & (7))));
self.ops[op1 as usize].mem.disp = ((self.read(16)) as i16 as i64);
}
fn build_movep_er(&mut self,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVEP,2,size);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_REGI_ADDR_DISP;
self.ops[op0 as usize].kind = M68K_OP_MEM;
self.ops[op0 as usize].mem.base_reg = ((M68K_REG_A0) + (((self.ir) & (7))));
self.ops[op0 as usize].mem.disp = ((self.read(16)) as i16 as i64);
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
}
fn build_moves(&mut self,size:i64){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVES,2,size);
let mut extension:i64 = ((self.read(16)) as u32 as i64);
op0 = 0;
op1 = 1;
if (((extension) & (0x00000800)))!=0 {
self.ops[op0 as usize].set_reg((((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7)))));
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((size) as u32 as i64));
} else {
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((size) as u32 as i64));
self.ops[op1 as usize].set_reg((((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7)))));
}
}
fn build_er_1(&mut self,opcode:i64,size:i64){
self.build_er_gen_1(1,((opcode) as i32 as i64),((size) as u8 as i64));
}
fn d68000_invalid(&mut self){
self.build_invalid(((self.ir) as i32 as i64));
}
fn d68000_illegal(&mut self){
self.build_illegal(((self.ir) as i32 as i64));
}
fn d68000_1010(&mut self){
self.build_invalid(((self.ir) as i32 as i64));
}
fn d68000_1111(&mut self){
self.build_invalid(((self.ir) as i32 as i64));
}
fn d68000_abcd_rr(&mut self){
self.build_rr(((M68K_INS_ABCD) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_abcd_mm(&mut self){
self.build_mm(((M68K_INS_ABCD) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_add_er_8(&mut self){
self.build_er_1(((M68K_INS_ADD) as i32 as i64),((1) as u8 as i64));
}
fn d68000_add_er_16(&mut self){
self.build_er_1(((M68K_INS_ADD) as i32 as i64),((2) as u8 as i64));
}
fn d68000_add_er_32(&mut self){
self.build_er_1(((M68K_INS_ADD) as i32 as i64),((4) as u8 as i64));
}
fn d68000_add_re_8(&mut self){
self.build_re_1(((M68K_INS_ADD) as i32 as i64),((1) as u8 as i64));
}
fn d68000_add_re_16(&mut self){
self.build_re_1(((M68K_INS_ADD) as i32 as i64),((2) as u8 as i64));
}
fn d68000_add_re_32(&mut self){
self.build_re_1(((M68K_INS_ADD) as i32 as i64),((4) as u8 as i64));
}
fn d68000_adda_16(&mut self){
self.build_ea_a(((M68K_INS_ADDA) as i32 as i64),((2) as u8 as i64));
}
fn d68000_adda_32(&mut self){
self.build_ea_a(((M68K_INS_ADDA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_addi_8(&mut self){
{let arg_0=((M68K_INS_ADDI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_addi_16(&mut self){
{let arg_0=((M68K_INS_ADDI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_addi_32(&mut self){
{let arg_0=((M68K_INS_ADDI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_addq_8(&mut self){
self.build_3bit_ea(((M68K_INS_ADDQ) as i32 as i64),((1) as i32 as i64));
}
fn d68000_addq_16(&mut self){
self.build_3bit_ea(((M68K_INS_ADDQ) as i32 as i64),((2) as i32 as i64));
}
fn d68000_addq_32(&mut self){
self.build_3bit_ea(((M68K_INS_ADDQ) as i32 as i64),((4) as i32 as i64));
}
fn d68000_addx_rr_8(&mut self){
self.build_rr(((M68K_INS_ADDX) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_addx_rr_16(&mut self){
self.build_rr(((M68K_INS_ADDX) as i32 as i64),((2) as u8 as i64),((0) as i32 as i64));
}
fn d68000_addx_rr_32(&mut self){
self.build_rr(((M68K_INS_ADDX) as i32 as i64),((4) as u8 as i64),((0) as i32 as i64));
}
fn d68000_addx_mm_8(&mut self){
self.build_mm(((M68K_INS_ADDX) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_addx_mm_16(&mut self){
self.build_mm(((M68K_INS_ADDX) as i32 as i64),((2) as u8 as i64),((0) as i32 as i64));
}
fn d68000_addx_mm_32(&mut self){
self.build_mm(((M68K_INS_ADDX) as i32 as i64),((4) as u8 as i64),((0) as i32 as i64));
}
fn d68000_and_er_8(&mut self){
self.build_er_1(((M68K_INS_AND) as i32 as i64),((1) as u8 as i64));
}
fn d68000_and_er_16(&mut self){
self.build_er_1(((M68K_INS_AND) as i32 as i64),((2) as u8 as i64));
}
fn d68000_and_er_32(&mut self){
self.build_er_1(((M68K_INS_AND) as i32 as i64),((4) as u8 as i64));
}
fn d68000_and_re_8(&mut self){
self.build_re_1(((M68K_INS_AND) as i32 as i64),((1) as u8 as i64));
}
fn d68000_and_re_16(&mut self){
self.build_re_1(((M68K_INS_AND) as i32 as i64),((2) as u8 as i64));
}
fn d68000_and_re_32(&mut self){
self.build_re_1(((M68K_INS_AND) as i32 as i64),((4) as u8 as i64));
}
fn d68000_andi_8(&mut self){
{let arg_0=((M68K_INS_ANDI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_andi_16(&mut self){
{let arg_0=((M68K_INS_ANDI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_andi_32(&mut self){
{let arg_0=((M68K_INS_ANDI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_andi_to_ccr(&mut self){
{let arg_0=((M68K_INS_ANDI) as i32 as i64);let arg_1=((self.read(8)) as i32 as i64);let arg_2=((1) as i32 as i64);let arg_3=M68K_REG_CCR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68000_andi_to_sr(&mut self){
{let arg_0=((M68K_INS_ANDI) as i32 as i64);let arg_1=((self.read(16)) as i32 as i64);let arg_2=((2) as i32 as i64);let arg_3=M68K_REG_SR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68000_asr_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ASR) as i32 as i64),((1) as i32 as i64));
}
fn d68000_asr_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ASR) as i32 as i64),((2) as i32 as i64));
}
fn d68000_asr_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ASR) as i32 as i64),((4) as i32 as i64));
}
fn d68000_asr_r_8(&mut self){
self.build_r(((M68K_INS_ASR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_asr_r_16(&mut self){
self.build_r(((M68K_INS_ASR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_asr_r_32(&mut self){
self.build_r(((M68K_INS_ASR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_asr_ea(&mut self){
self.build_ea(((M68K_INS_ASR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_asl_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ASL) as i32 as i64),((1) as i32 as i64));
}
fn d68000_asl_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ASL) as i32 as i64),((2) as i32 as i64));
}
fn d68000_asl_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ASL) as i32 as i64),((4) as i32 as i64));
}
fn d68000_asl_r_8(&mut self){
self.build_r(((M68K_INS_ASL) as i32 as i64),((1) as u8 as i64));
}
fn d68000_asl_r_16(&mut self){
self.build_r(((M68K_INS_ASL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_asl_r_32(&mut self){
self.build_r(((M68K_INS_ASL) as i32 as i64),((4) as u8 as i64));
}
fn d68000_asl_ea(&mut self){
self.build_ea(((M68K_INS_ASL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_bcc_8(&mut self){
self.build_bcc(((1) as i32 as i64),((i64::from((self.ir) as i8)) as i32 as i64));
}
fn d68000_bcc_16(&mut self){
{let arg_0=((2) as i32 as i64);let arg_1=((i64::from((self.read(16)) as i16)) as i32 as i64);self.build_bcc(arg_0,arg_1)};
}
fn d68020_bcc_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((4) as i32 as i64);let arg_1=((self.read(32)) as i32 as i64);self.build_bcc(arg_0,arg_1)};
}
fn d68000_bchg_r(&mut self){
self.build_re_1(((M68K_INS_BCHG) as i32 as i64),((1) as u8 as i64));
}
fn d68000_bchg_s(&mut self){
{let arg_0=((M68K_INS_BCHG) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_bclr_r(&mut self){
self.build_re_1(((M68K_INS_BCLR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_bclr_s(&mut self){
{let arg_0=((M68K_INS_BCLR) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68010_bkpt(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_absolute_jump_with_immediate(((M68K_INS_BKPT) as i32 as i64),((0) as i32 as i64),((((self.ir) & (7))) as i32 as i64));
}
fn d68020_bfchg(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFCHG) as i32 as i64),((0) as i32 as i64));
}
fn d68020_bfclr(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFCLR) as i32 as i64),((0) as i32 as i64));
}
fn d68020_bfexts(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFEXTS) as i32 as i64),((1) as i32 as i64));
}
fn d68020_bfextu(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFEXTU) as i32 as i64),((1) as i32 as i64));
}
fn d68020_bfffo(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFFFO) as i32 as i64),((1) as i32 as i64));
}
fn d68020_bfins(&mut self){

let mut temp:super::Slot;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFINS) as i32 as i64),((1) as i32 as i64));
temp = self.ops[(0) as usize];
self.ops[(0) as usize] = self.ops[(1) as usize];
self.ops[(1) as usize] = temp;
}
fn d68020_bfset(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_bitfield_ins(((M68K_INS_BFSET) as i32 as i64),((0) as i32 as i64));
}
fn d68020_bftst(&mut self){
self.build_bitfield_ins(((M68K_INS_BFTST) as i32 as i64),((0) as i32 as i64));
}
fn d68000_bra_8(&mut self){
self.build_relative_branch(((M68K_INS_BRA) as i32 as i64),((1) as i32 as i64),((i64::from((self.ir) as i8)) as i32 as i64));
}
fn d68000_bra_16(&mut self){
{let arg_0=((M68K_INS_BRA) as i32 as i64);let arg_1=((2) as i32 as i64);let arg_2=((i64::from((self.read(16)) as i16)) as i32 as i64);self.build_relative_branch(arg_0,arg_1,arg_2)};
}
fn d68020_bra_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_BRA) as i32 as i64);let arg_1=((4) as i32 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_relative_branch(arg_0,arg_1,arg_2)};
}
fn d68000_bset_r(&mut self){
self.build_re_1(((M68K_INS_BSET) as i32 as i64),((1) as u8 as i64));
}
fn d68000_bset_s(&mut self){
{let arg_0=((M68K_INS_BSET) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_bsr_8(&mut self){
self.build_relative_branch(((M68K_INS_BSR) as i32 as i64),((1) as i32 as i64),((i64::from((self.ir) as i8)) as i32 as i64));
}
fn d68000_bsr_16(&mut self){
{let arg_0=((M68K_INS_BSR) as i32 as i64);let arg_1=((2) as i32 as i64);let arg_2=((i64::from((self.read(16)) as i16)) as i32 as i64);self.build_relative_branch(arg_0,arg_1,arg_2)};
}
fn d68020_bsr_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_BSR) as i32 as i64);let arg_1=((4) as i32 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_relative_branch(arg_0,arg_1,arg_2)};
}
fn d68000_btst_r(&mut self){
self.build_re_1(((M68K_INS_BTST) as i32 as i64),((4) as u8 as i64));
}
fn d68000_btst_s(&mut self){
{let arg_0=((M68K_INS_BTST) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_callm(&mut self){
if (i64::from((((self.cpu) & (4)))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CALLM) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cas_8(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_d_d_ea(((M68K_INS_CAS) as i32 as i64),((1) as i32 as i64));
}
fn d68020_cas_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_d_d_ea(((M68K_INS_CAS) as i32 as i64),((2) as i32 as i64));
}
fn d68020_cas_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_d_d_ea(((M68K_INS_CAS) as i32 as i64),((4) as i32 as i64));
}
fn d68020_cas2_16(&mut self){
self.build_cas2(((2) as i32 as i64));
}
fn d68020_cas2_32(&mut self){
self.build_cas2(((4) as i32 as i64));
}
fn d68000_chk_16(&mut self){
self.build_er_1(((M68K_INS_CHK) as i32 as i64),((2) as u8 as i64));
}
fn d68020_chk_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_er_1(((M68K_INS_CHK) as i32 as i64),((4) as u8 as i64));
}
fn d68020_chk2_cmp2_8(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_chk2_cmp2(((1) as i32 as i64));
}
fn d68020_chk2_cmp2_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_chk2_cmp2(((2) as i32 as i64));
}
fn d68020_chk2_cmp2_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_chk2_cmp2(((4) as i32 as i64));
}
fn d68040_cinv(&mut self){
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_cpush_cinv(((M68K_INS_CINVL) as i32 as i64));
}
fn d68000_clr_8(&mut self){
self.build_ea(((M68K_INS_CLR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_clr_16(&mut self){
self.build_ea(((M68K_INS_CLR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_clr_32(&mut self){
self.build_ea(((M68K_INS_CLR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_cmp_8(&mut self){
self.build_er_1(((M68K_INS_CMP) as i32 as i64),((1) as u8 as i64));
}
fn d68000_cmp_16(&mut self){
self.build_er_1(((M68K_INS_CMP) as i32 as i64),((2) as u8 as i64));
}
fn d68000_cmp_32(&mut self){
self.build_er_1(((M68K_INS_CMP) as i32 as i64),((4) as u8 as i64));
}
fn d68000_cmpa_16(&mut self){
self.build_ea_a(((M68K_INS_CMPA) as i32 as i64),((2) as u8 as i64));
}
fn d68000_cmpa_32(&mut self){
self.build_ea_a(((M68K_INS_CMPA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_cmpi_8(&mut self){
{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcdi_8(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcix_8(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_cmpi_16(&mut self){
{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcdi_16(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcix_16(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_cmpi_32(&mut self){
{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcdi_32(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68020_cmpi_pcix_32(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_CMPI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_cmpm_8(&mut self){
self.build_pi_pi(((M68K_INS_CMPM) as i32 as i64),((1) as i32 as i64));
}
fn d68000_cmpm_16(&mut self){
self.build_pi_pi(((M68K_INS_CMPM) as i32 as i64),((2) as i32 as i64));
}
fn d68000_cmpm_32(&mut self){
self.build_pi_pi(((M68K_INS_CMPM) as i32 as i64),((4) as i32 as i64));
}
fn make_cpbcc_operand(&mut self,op:i64,size:i64,displacement:i64){
self.ops[op as usize].address_mode = M68K_AM_BRANCH_DISPLACEMENT;
self.ops[op as usize].kind = M68K_OP_BR_DISP;
self.ops[op as usize].branch.disp = displacement;
self.ops[op as usize].branch.disp_size = size;
}
fn d68020_cpbcc_16(&mut self){
let mut op0:i64;

if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

if (i64::from(((i64::from((self.ir) == (0xf280)))!=0) && ((i64::from((self.peek(16)) == (0)))!=0)))!=0 {
self.id = M68K_INS_FNOP;
self.pc += 2;
return;
}
self.id += ((self.ir) & (0x2f));
self.init(M68K_INS_FBF,1,2);
op0 = 0;
{let arg_0=op0;let arg_1=((M68K_OP_BR_DISP_SIZE_WORD) as i32 as i64);let arg_2=((i64::from((self.read(16)) as i16)) as i32 as i64);self.make_cpbcc_operand(arg_0,arg_1,arg_2)};
self.groups.push((M68K_GRP_JUMP) as u8);
self.groups.push((M68K_GRP_BRANCH_RELATIVE) as u8);
}
fn d68020_cpbcc_32(&mut self){

let mut op0:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.id += ((self.ir) & (0x2f));
self.init(M68K_INS_FBF,1,4);
op0 = 0;
{let arg_0=op0;let arg_1=((M68K_OP_BR_DISP_SIZE_LONG) as i32 as i64);let arg_2=((self.read(32)) as i32 as i64);self.make_cpbcc_operand(arg_0,arg_1,arg_2)};
self.groups.push((M68K_GRP_JUMP) as u8);
self.groups.push((M68K_GRP_BRANCH_RELATIVE) as u8);
}
fn d68020_cpdbcc(&mut self){

let mut op0:i64;
let mut op1:i64;
let mut ext1:i64;
let mut ext2:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

ext1 = self.read(16);
ext2 = self.read(16);
self.id += ((ext1) & (0x2f));
self.init(M68K_INS_FDBF,2,0);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
self.make_cpbcc_operand(op1,((M68K_OP_BR_DISP_SIZE_WORD) as i32 as i64),((((i64::from((ext2) as i16)) + (2))) as i32 as i64));
self.groups.push((M68K_GRP_JUMP) as u8);
self.groups.push((M68K_GRP_BRANCH_RELATIVE) as u8);
}
fn fmove_fpcr(&mut self,extension:i64){
let mut special:i64;
let mut op_ea:i64;
let mut regsel:i64 = ((((((extension) >> (10))) & (0x7))) as i32 as i64);
let mut dir:i64 = ((((((extension) >> (13))) & (0x1))) as i32 as i64);
self.init(M68K_INS_FMOVE,2,4);
special = 0;
op_ea = 1;
if (i64::from((dir)==0))!=0 {
let mut t:i64 = special;
special = op_ea;
op_ea = t;
}
self.get_ea_mode_op(op_ea,((self.ir) as u32 as i64),((4) as u32 as i64));
if (((regsel) & (4)))!=0 {self.ops[special as usize].set_reg(M68K_REG_FPCR);} else {if (((regsel) & (2)))!=0 {self.ops[special as usize].set_reg(M68K_REG_FPSR);} else {if (((regsel) & (1)))!=0 {self.ops[special as usize].set_reg(M68K_REG_FPIAR);}}}
}
fn fmovem(&mut self,extension:i64){
let mut op_reglist:i64;
let mut op_ea:i64;
let mut dir:i64 = ((((((extension) >> (13))) & (0x1))) as i32 as i64);
let mut mode:i64 = ((((((extension) >> (11))) & (0x3))) as i32 as i64);
let mut reglist:i64 = ((((extension) & (0xff))) as u32 as i64);
self.init(M68K_INS_FMOVEM,2,0);
op_reglist = 0;
op_ea = 1;
if (i64::from((dir)==0))!=0 {
let mut t:i64 = op_reglist;
op_reglist = op_ea;
op_ea = t;
}
self.get_ea_mode_op(op_ea,((self.ir) as u32 as i64),((0) as u32 as i64));
match mode{
1 => {self.ops[op_reglist as usize].set_reg(((M68K_REG_D0) + (((((reglist) >> (4))) & (7)))));},
0 => {self.ops[op_reglist as usize].address_mode = M68K_AM_NONE;self.ops[op_reglist as usize].kind = M68K_OP_REG_BITS;self.ops[op_reglist as usize].register_bits = ((reglist) << (16));},
2 => {self.ops[op_reglist as usize].address_mode = M68K_AM_NONE;self.ops[op_reglist as usize].kind = M68K_OP_REG_BITS;self.ops[op_reglist as usize].register_bits = ((((i64::from((reglist as u8).reverse_bits())) as u32 as i64)) << (16));},
_ => (),
}
}
fn d68020_cpgen(&mut self){

let mut op0:i64;
let mut op1:i64;
let mut supports_single_op:i64;
let mut next:i64;
let mut rm:i64;
let mut src:i64;
let mut dst:i64;
let mut opmode:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

supports_single_op = 1;
next = self.read(16);
rm = ((((next) >> (14))) & (0x1));
src = ((((next) >> (10))) & (0x7));
dst = ((((next) >> (7))) & (0x7));
opmode = ((next) & (0x3f));
if (i64::from(((i64::from((((((((((((1) << (((5) + (1))))) - (1))) & (!(((((1) << (0))) - (1)))))) & (self.ir))) >> (0))) == (0)))!=0) && ((i64::from((((((((((((1) << (((15) + (1))))) - (1))) & (!(((((1) << (10))) - (1)))))) & (next))) >> (10))) == (0x17)))!=0)))!=0 {
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_FMOVECR,2,0);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].payload = ((next) & (0x3f));
self.ops[op1 as usize].set_reg(((M68K_REG_FP0) + (((((next) >> (7))) & (7)))));
return;
}
match ((((next) >> (13))) & (0x7)){
0x4 | 0x5 => {self.fmove_fpcr(((next) as u32 as i64));return;},
0x6 | 0x7 => {self.fmovem(((next) as u32 as i64));return;},
_ => (),
}
if (((((next) >> (6))) & (1)))!=0 {opmode &= !(4);}
match opmode{
0x00 => {self.id = M68K_INS_FMOVE;supports_single_op = 0;},
0x01 => {self.id = M68K_INS_FINT;},
0x02 => {self.id = M68K_INS_FSINH;},
0x03 => {self.id = M68K_INS_FINTRZ;},
0x04 => {self.id = M68K_INS_FSQRT;},
0x06 => {self.id = M68K_INS_FLOGNP1;},
0x08 => {self.id = M68K_INS_FETOXM1;},
0x09 => {self.id = M68K_INS_FATANH;},
0x0a => {self.id = M68K_INS_FATAN;},
0x0c => {self.id = M68K_INS_FASIN;},
0x0d => {self.id = M68K_INS_FATANH;},
0x0e => {self.id = M68K_INS_FSIN;},
0x0f => {self.id = M68K_INS_FTAN;},
0x10 => {self.id = M68K_INS_FETOX;},
0x11 => {self.id = M68K_INS_FTWOTOX;},
0x12 => {self.id = M68K_INS_FTENTOX;},
0x14 => {self.id = M68K_INS_FLOGN;},
0x15 => {self.id = M68K_INS_FLOG10;},
0x16 => {self.id = M68K_INS_FLOG2;},
0x18 => {self.id = M68K_INS_FABS;},
0x19 => {self.id = M68K_INS_FCOSH;},
0x1a => {self.id = M68K_INS_FNEG;},
0x1c => {self.id = M68K_INS_FACOS;},
0x1d => {self.id = M68K_INS_FCOS;},
0x1e => {self.id = M68K_INS_FGETEXP;},
0x1f => {self.id = M68K_INS_FGETMAN;},
0x20 => {self.id = M68K_INS_FDIV;supports_single_op = 0;},
0x21 => {self.id = M68K_INS_FMOD;supports_single_op = 0;},
0x22 => {self.id = M68K_INS_FADD;supports_single_op = 0;},
0x23 => {self.id = M68K_INS_FMUL;supports_single_op = 0;},
0x24 => {self.id = M68K_INS_FSGLDIV;supports_single_op = 0;},
0x25 => {self.id = M68K_INS_FREM;},
0x26 => {self.id = M68K_INS_FSCALE;},
0x27 => {self.id = M68K_INS_FSGLMUL;},
0x28 => {self.id = M68K_INS_FSUB;supports_single_op = 0;},
0x38 => {self.id = M68K_INS_FCMP;supports_single_op = 0;},
0x3a => {self.id = M68K_INS_FTST;},
_ => {},
}
if (((((next) >> (6))) & (1)))!=0 {
if (((((next) >> (2))) & (1)))!=0 {self.id += 2;} else {self.id += 1;}
}

self.op_count = 2;
self.size_kind = M68K_SIZE_TYPE_CPU;
self.width = 0;
if (i64::from(((i64::from((opmode) == (0x00)))!=0) && ((i64::from((((((next) >> (13))) & (0x1))) != (0)))!=0)))!=0 {
op0 = 1;
op1 = 0;
} else {
op0 = 0;
op1 = 1;
}
if (i64::from(((i64::from(((i64::from((rm) == (0)))!=0) && ((supports_single_op)!=0)))!=0) && ((i64::from((src) == (dst)))!=0)))!=0 {
self.op_count = 1;
self.ops[op0 as usize].set_reg(((M68K_REG_FP0) + (dst)));
return;
}
if (i64::from((rm) == (1)))!=0 {
match src{
0x00 => {self.width = M68K_CPU_SIZE_LONG;self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((4) as u32 as i64));},
0x06 => {self.width = M68K_CPU_SIZE_BYTE;self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((1) as u32 as i64));},
0x04 => {self.width = M68K_CPU_SIZE_WORD;self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((2) as u32 as i64));},
0x01 => {self.size_kind = M68K_SIZE_TYPE_FPU;self.width = M68K_FPU_SIZE_SINGLE;self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((4) as u32 as i64));self.ops[op0 as usize].kind = M68K_OP_FP_SINGLE;},
0x05 => {self.size_kind = M68K_SIZE_TYPE_FPU;self.width = M68K_FPU_SIZE_DOUBLE;self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((8) as u32 as i64));self.ops[op0 as usize].kind = M68K_OP_FP_DOUBLE;},
_ => {self.size_kind = M68K_SIZE_TYPE_FPU;self.width = M68K_FPU_SIZE_EXTENDED;},
}
} else {
self.ops[op0 as usize].set_reg(((M68K_REG_FP0) + (src)));
}
self.ops[op1 as usize].set_reg(((M68K_REG_FP0) + (dst)));
}
fn d68020_cprestore(&mut self){

if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.init(M68K_INS_FRESTORE,1,0);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((1) as u32 as i64));
}
fn d68020_cpsave(&mut self){

if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.init(M68K_INS_FSAVE,1,0);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((1) as u32 as i64));
}
fn d68020_cpscc(&mut self){

if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.init(M68K_INS_FSF,1,1);
self.id += ((self.read(16)) & (0x2f));
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((1) as u32 as i64));
}
fn d68020_cptrapcc_0(&mut self){
let mut extension1:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension1 = self.read(16);
self.init(M68K_INS_FTRAPF,0,0);
self.id += ((extension1) & (0x2f));
}
fn d68020_cptrapcc_16(&mut self){
let mut extension1:i64;
let mut extension2:i64;
let mut op0:i64;

if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension1 = self.read(16);
extension2 = self.read(16);
self.init(M68K_INS_FTRAPF,1,2);
self.id += ((extension1) & (0x2f));
op0 = 0;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].payload = extension2;
}
fn d68020_cptrapcc_32(&mut self){
let mut extension1:i64;
let mut extension2:i64;

let mut op0:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension1 = self.read(16);
extension2 = self.read(32);
self.init(M68K_INS_FTRAPF,1,2);
self.id += ((extension1) & (0x2f));
op0 = 0;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].payload = extension2;
}
fn d68040_cpush(&mut self){
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_cpush_cinv(((M68K_INS_CPUSHL) as i32 as i64));
}
fn d68000_dbra(&mut self){
{let arg_0=((M68K_INS_DBRA) as i32 as i64);let arg_1=((0) as i32 as i64);let arg_2=((i64::from((self.read(16)) as i16)) as i32 as i64);self.build_dbxx(arg_0,arg_1,arg_2)};
}
fn d68000_dbcc(&mut self){
{let arg_0=((0) as i32 as i64);let arg_1=((i64::from((self.read(16)) as i16)) as i32 as i64);self.build_dbcc(arg_0,arg_1)};
}
fn d68000_divs(&mut self){
self.build_er_1(((M68K_INS_DIVS) as i32 as i64),((2) as u8 as i64));
}
fn d68000_divu(&mut self){
self.build_er_1(((M68K_INS_DIVU) as i32 as i64),((2) as u8 as i64));
}
fn d68020_divl(&mut self){
let mut extension:i64;
let mut insn_signed:i64;

let mut op0:i64;
let mut op1:i64;
let mut reg_0:i64;
let mut reg_1:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension = self.read(16);
insn_signed = 0;
if (((extension) & (0x00000800)))!=0 {insn_signed = 1;}
self.init((if insn_signed!=0 { M68K_INS_DIVS } else { M68K_INS_DIVU }),2,4);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((4) as u32 as i64));
reg_0 = ((extension) & (7));
reg_1 = ((((extension) >> (12))) & (7));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].kind = M68K_OP_REG_PAIR;
self.ops[op1 as usize].set_reg(((reg_0) + (M68K_REG_D0)));
self.ops[op1 as usize].set_second(((reg_1) + (M68K_REG_D0)));
if (i64::from(((i64::from((reg_0) == (reg_1)))!=0) || ((i64::from((((extension) & (0x00000400)))==0))!=0)))!=0 {
self.ops[op1 as usize].kind = M68K_OP_REG;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (reg_1)));
}
}
fn d68000_eor_8(&mut self){
self.build_re_1(((M68K_INS_EOR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_eor_16(&mut self){
self.build_re_1(((M68K_INS_EOR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_eor_32(&mut self){
self.build_re_1(((M68K_INS_EOR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_eori_8(&mut self){
{let arg_0=((M68K_INS_EORI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_eori_16(&mut self){
{let arg_0=((M68K_INS_EORI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_eori_32(&mut self){
{let arg_0=((M68K_INS_EORI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_eori_to_ccr(&mut self){
{let arg_0=((M68K_INS_EORI) as i32 as i64);let arg_1=((self.read(8)) as i32 as i64);let arg_2=((1) as i32 as i64);let arg_3=M68K_REG_CCR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68000_eori_to_sr(&mut self){
{let arg_0=((M68K_INS_EORI) as i32 as i64);let arg_1=((self.read(16)) as i32 as i64);let arg_2=((2) as i32 as i64);let arg_3=M68K_REG_SR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68000_exg_dd(&mut self){
self.build_r(((M68K_INS_EXG) as i32 as i64),((4) as u8 as i64));
}
fn d68000_exg_aa(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_EXG,2,4);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((((self.ir) >> (9))) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
}
fn d68000_exg_da(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_EXG,2,4);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
}
fn d68000_ext_16(&mut self){
self.build_d(((M68K_INS_EXT) as i32 as i64),((2) as i32 as i64));
}
fn d68000_ext_32(&mut self){
self.build_d(((M68K_INS_EXT) as i32 as i64),((4) as i32 as i64));
}
fn d68020_extb_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_d(((M68K_INS_EXTB) as i32 as i64),((4) as i32 as i64));
}
fn d68000_jmp(&mut self){
self.init(M68K_INS_JMP,1,0);
self.groups.push((M68K_GRP_JUMP) as u8);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((4) as u32 as i64));
}
fn d68000_jsr(&mut self){
self.init(M68K_INS_JSR,1,0);
self.groups.push((M68K_GRP_JUMP) as u8);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((4) as u32 as i64));
}
fn d68000_lea(&mut self){
self.build_ea_a(((M68K_INS_LEA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_link_16(&mut self){
{let arg_0=((self.read(16)) as i32 as i64);let arg_1=((2) as i32 as i64);self.build_link(arg_0,arg_1)};
}
fn d68020_link_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((self.read(32)) as i32 as i64);let arg_1=((4) as i32 as i64);self.build_link(arg_0,arg_1)};
}
fn d68000_lsr_s_8(&mut self){
self.build_3bit_d(((M68K_INS_LSR) as i32 as i64),((1) as i32 as i64));
}
fn d68000_lsr_s_16(&mut self){
self.build_3bit_d(((M68K_INS_LSR) as i32 as i64),((2) as i32 as i64));
}
fn d68000_lsr_s_32(&mut self){
self.build_3bit_d(((M68K_INS_LSR) as i32 as i64),((4) as i32 as i64));
}
fn d68000_lsr_r_8(&mut self){
self.build_r(((M68K_INS_LSR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_lsr_r_16(&mut self){
self.build_r(((M68K_INS_LSR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_lsr_r_32(&mut self){
self.build_r(((M68K_INS_LSR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_lsr_ea(&mut self){
self.build_ea(((M68K_INS_LSR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_lsl_s_8(&mut self){
self.build_3bit_d(((M68K_INS_LSL) as i32 as i64),((1) as i32 as i64));
}
fn d68000_lsl_s_16(&mut self){
self.build_3bit_d(((M68K_INS_LSL) as i32 as i64),((2) as i32 as i64));
}
fn d68000_lsl_s_32(&mut self){
self.build_3bit_d(((M68K_INS_LSL) as i32 as i64),((4) as i32 as i64));
}
fn d68000_lsl_r_8(&mut self){
self.build_r(((M68K_INS_LSL) as i32 as i64),((1) as u8 as i64));
}
fn d68000_lsl_r_16(&mut self){
self.build_r(((M68K_INS_LSL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_lsl_r_32(&mut self){
self.build_r(((M68K_INS_LSL) as i32 as i64),((4) as u8 as i64));
}
fn d68000_lsl_ea(&mut self){
self.build_ea(((M68K_INS_LSL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_move_8(&mut self){
self.build_ea_ea(((M68K_INS_MOVE) as i32 as i64),((1) as i32 as i64));
}
fn d68000_move_16(&mut self){
self.build_ea_ea(((M68K_INS_MOVE) as i32 as i64),((2) as i32 as i64));
}
fn d68000_move_32(&mut self){
self.build_ea_ea(((M68K_INS_MOVE) as i32 as i64),((4) as i32 as i64));
}
fn d68000_movea_16(&mut self){
self.build_ea_a(((M68K_INS_MOVEA) as i32 as i64),((2) as u8 as i64));
}
fn d68000_movea_32(&mut self){
self.build_ea_a(((M68K_INS_MOVEA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_move_to_ccr(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVE,2,2);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((1) as u32 as i64));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(M68K_REG_CCR);
}
fn d68010_move_fr_ccr(&mut self){
let mut op0:i64;
let mut op1:i64;

if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.init(M68K_INS_MOVE,2,2);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(M68K_REG_CCR);
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((1) as u32 as i64));
}
fn d68000_move_fr_sr(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVE,2,2);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(M68K_REG_SR);
self.get_ea_mode_op(op1,((self.ir) as u32 as i64),((2) as u32 as i64));
}
fn d68000_move_to_sr(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVE,2,2);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((2) as u32 as i64));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(M68K_REG_SR);
}
fn d68000_move_fr_usp(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVE,2,0);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(M68K_REG_USP);
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
}
fn d68000_move_to_usp(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVE,2,0);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].address_mode = M68K_AM_NONE;
self.ops[op0 as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].set_reg(M68K_REG_USP);
}
fn d68010_movec(&mut self){
let mut extension:i64;
let mut reg:i64;

let mut op0:i64;
let mut op1:i64;
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension = self.read(16);
reg = M68K_REG_INVALID;
self.init(M68K_INS_MOVEC,2,0);
op0 = 0;
op1 = 1;
match ((extension) & (0xfff)){
0x000 => {reg = M68K_REG_SFC;},
0x001 => {reg = M68K_REG_DFC;},
0x800 => {reg = M68K_REG_USP;},
0x801 => {reg = M68K_REG_VBR;},
0x002 => {reg = M68K_REG_CACR;},
0x802 => {reg = M68K_REG_CAAR;},
0x803 => {reg = M68K_REG_MSP;},
0x804 => {reg = M68K_REG_ISP;},
0x003 => {reg = M68K_REG_TC;},
0x004 => {reg = M68K_REG_ITT0;},
0x005 => {reg = M68K_REG_ITT1;},
0x006 => {reg = M68K_REG_DTT0;},
0x007 => {reg = M68K_REG_DTT1;},
0x805 => {reg = M68K_REG_MMUSR;},
0x806 => {reg = M68K_REG_URP;},
0x807 => {reg = M68K_REG_SRP;},
_ => (),
}
if (((self.ir) & (0x00000001)))!=0 {
self.ops[op0 as usize].set_reg((((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7)))));
self.ops[op1 as usize].set_reg(reg);
} else {
self.ops[op0 as usize].set_reg(reg);
self.ops[op1 as usize].set_reg((((if ((extension) & (0x00008000))!=0 { M68K_REG_A0 } else { M68K_REG_D0 })) + (((((extension) >> (12))) & (7)))));
}
}
fn d68000_movem_pd_16(&mut self){
self.build_movem_re(((M68K_INS_MOVEM) as i32 as i64),((2) as i32 as i64));
}
fn d68000_movem_pd_32(&mut self){
self.build_movem_re(((M68K_INS_MOVEM) as i32 as i64),((4) as i32 as i64));
}
fn d68000_movem_er_16(&mut self){
self.build_movem_er(((M68K_INS_MOVEM) as i32 as i64),((2) as i32 as i64));
}
fn d68000_movem_er_32(&mut self){
self.build_movem_er(((M68K_INS_MOVEM) as i32 as i64),((4) as i32 as i64));
}
fn d68000_movem_re_16(&mut self){
self.build_movem_re(((M68K_INS_MOVEM) as i32 as i64),((2) as i32 as i64));
}
fn d68000_movem_re_32(&mut self){
self.build_movem_re(((M68K_INS_MOVEM) as i32 as i64),((4) as i32 as i64));
}
fn d68000_movep_re_16(&mut self){
self.build_movep_re(((2) as i32 as i64));
}
fn d68000_movep_re_32(&mut self){
self.build_movep_re(((4) as i32 as i64));
}
fn d68000_movep_er_16(&mut self){
self.build_movep_er(((2) as i32 as i64));
}
fn d68000_movep_er_32(&mut self){
self.build_movep_er(((4) as i32 as i64));
}
fn d68010_moves_8(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_moves(((1) as i32 as i64));
}
fn d68010_moves_16(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_moves(((2) as i32 as i64));
}
fn d68010_moves_32(&mut self){
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_moves(((4) as i32 as i64));
}
fn d68000_moveq(&mut self){
let mut op0:i64;
let mut op1:i64;
self.init(M68K_INS_MOVEQ,2,0);
op0 = 0;
op1 = 1;
self.ops[op0 as usize].kind = M68K_OP_IMM;
self.ops[op0 as usize].address_mode = M68K_AM_IMMEDIATE;
self.ops[op0 as usize].payload = ((self.ir) & (0xff));
self.ops[op1 as usize].address_mode = M68K_AM_REG_DIRECT_DATA;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (((((self.ir) >> (9))) & (7)))));
}
fn d68040_move16_pi_pi(&mut self){
let data = [((self.ir) & (7)),((((self.read(16)) >> (12))) & (7))];
let modes = [M68K_AM_REGI_ADDR_POST_INC,M68K_AM_REGI_ADDR_POST_INC];
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_move16(data,modes);
}
fn d68040_move16_pi_al(&mut self){
let data = [((self.ir) & (7)),self.read(32)];
let modes = [M68K_AM_REGI_ADDR_POST_INC,M68K_AM_ABSOLUTE_DATA_LONG];
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_move16(data,modes);
}
fn d68040_move16_al_pi(&mut self){
let data = [self.read(32),((self.ir) & (7))];
let modes = [M68K_AM_ABSOLUTE_DATA_LONG,M68K_AM_REGI_ADDR_POST_INC];
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_move16(data,modes);
}
fn d68040_move16_ai_al(&mut self){
let data = [((self.ir) & (7)),self.read(32)];
let modes = [M68K_AM_REG_DIRECT_ADDR,M68K_AM_ABSOLUTE_DATA_LONG];
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_move16(data,modes);
}
fn d68040_move16_al_ai(&mut self){
let data = [self.read(32),((self.ir) & (7))];
let modes = [M68K_AM_ABSOLUTE_DATA_LONG,M68K_AM_REG_DIRECT_ADDR];
if (i64::from((((self.cpu) & (16)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_move16(data,modes);
}
fn d68000_muls(&mut self){
self.build_er_1(((M68K_INS_MULS) as i32 as i64),((2) as u8 as i64));
}
fn d68000_mulu(&mut self){
self.build_er_1(((M68K_INS_MULU) as i32 as i64),((2) as u8 as i64));
}
fn d68020_mull(&mut self){
let mut extension:i64;
let mut insn_signed:i64;

let mut op0:i64;
let mut op1:i64;
let mut reg_0:i64;
let mut reg_1:i64;
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

extension = self.read(16);
insn_signed = 0;
if (((extension) & (0x00000800)))!=0 {insn_signed = 1;}
self.init((if insn_signed!=0 { M68K_INS_MULS } else { M68K_INS_MULU }),2,4);
op0 = 0;
op1 = 1;
self.get_ea_mode_op(op0,((self.ir) as u32 as i64),((4) as u32 as i64));
reg_0 = ((extension) & (7));
reg_1 = ((((extension) >> (12))) & (7));
self.ops[op1 as usize].address_mode = M68K_AM_NONE;
self.ops[op1 as usize].kind = M68K_OP_REG_PAIR;
self.ops[op1 as usize].set_reg(((reg_0) + (M68K_REG_D0)));
self.ops[op1 as usize].set_second(((reg_1) + (M68K_REG_D0)));
if (i64::from((((extension) & (0x00000400)))==0))!=0 {
self.ops[op1 as usize].kind = M68K_OP_REG;
self.ops[op1 as usize].set_reg(((M68K_REG_D0) + (reg_1)));
}
}
fn d68000_nbcd(&mut self){
self.build_ea(((M68K_INS_NBCD) as i32 as i64),((1) as u8 as i64));
}
fn d68000_neg_8(&mut self){
self.build_ea(((M68K_INS_NEG) as i32 as i64),((1) as u8 as i64));
}
fn d68000_neg_16(&mut self){
self.build_ea(((M68K_INS_NEG) as i32 as i64),((2) as u8 as i64));
}
fn d68000_neg_32(&mut self){
self.build_ea(((M68K_INS_NEG) as i32 as i64),((4) as u8 as i64));
}
fn d68000_negx_8(&mut self){
self.build_ea(((M68K_INS_NEGX) as i32 as i64),((1) as u8 as i64));
}
fn d68000_negx_16(&mut self){
self.build_ea(((M68K_INS_NEGX) as i32 as i64),((2) as u8 as i64));
}
fn d68000_negx_32(&mut self){
self.build_ea(((M68K_INS_NEGX) as i32 as i64),((4) as u8 as i64));
}
fn d68000_nop(&mut self){
self.id = M68K_INS_NOP;
}
fn d68000_not_8(&mut self){
self.build_ea(((M68K_INS_NOT) as i32 as i64),((1) as u8 as i64));
}
fn d68000_not_16(&mut self){
self.build_ea(((M68K_INS_NOT) as i32 as i64),((2) as u8 as i64));
}
fn d68000_not_32(&mut self){
self.build_ea(((M68K_INS_NOT) as i32 as i64),((4) as u8 as i64));
}
fn d68000_or_er_8(&mut self){
self.build_er_1(((M68K_INS_OR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_or_er_16(&mut self){
self.build_er_1(((M68K_INS_OR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_or_er_32(&mut self){
self.build_er_1(((M68K_INS_OR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_or_re_8(&mut self){
self.build_re_1(((M68K_INS_OR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_or_re_16(&mut self){
self.build_re_1(((M68K_INS_OR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_or_re_32(&mut self){
self.build_re_1(((M68K_INS_OR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_ori_8(&mut self){
{let arg_0=((M68K_INS_ORI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_ori_16(&mut self){
{let arg_0=((M68K_INS_ORI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_ori_32(&mut self){
{let arg_0=((M68K_INS_ORI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_ori_to_ccr(&mut self){
{let arg_0=((M68K_INS_ORI) as i32 as i64);let arg_1=((self.read(8)) as i32 as i64);let arg_2=((1) as i32 as i64);let arg_3=M68K_REG_CCR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68000_ori_to_sr(&mut self){
{let arg_0=((M68K_INS_ORI) as i32 as i64);let arg_1=((self.read(16)) as i32 as i64);let arg_2=((2) as i32 as i64);let arg_3=M68K_REG_SR;self.build_imm_special_reg(arg_0,arg_1,arg_2,arg_3)};
}
fn d68020_pack_rr(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_PACK) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_rr(arg_0,arg_1,arg_2)};
}
fn d68020_pack_mm(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_PACK) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_mm(arg_0,arg_1,arg_2)};
}
fn d68000_pea(&mut self){
self.build_ea(((M68K_INS_PEA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_reset(&mut self){
self.id = M68K_INS_RESET;
}
fn d68000_ror_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ROR) as i32 as i64),((1) as i32 as i64));
}
fn d68000_ror_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ROR) as i32 as i64),((2) as i32 as i64));
}
fn d68000_ror_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ROR) as i32 as i64),((4) as i32 as i64));
}
fn d68000_ror_r_8(&mut self){
self.build_r(((M68K_INS_ROR) as i32 as i64),((1) as u8 as i64));
}
fn d68000_ror_r_16(&mut self){
self.build_r(((M68K_INS_ROR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_ror_r_32(&mut self){
self.build_r(((M68K_INS_ROR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_ror_ea(&mut self){
self.build_ea(((M68K_INS_ROR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_rol_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ROL) as i32 as i64),((1) as i32 as i64));
}
fn d68000_rol_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ROL) as i32 as i64),((2) as i32 as i64));
}
fn d68000_rol_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ROL) as i32 as i64),((4) as i32 as i64));
}
fn d68000_rol_r_8(&mut self){
self.build_r(((M68K_INS_ROL) as i32 as i64),((1) as u8 as i64));
}
fn d68000_rol_r_16(&mut self){
self.build_r(((M68K_INS_ROL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_rol_r_32(&mut self){
self.build_r(((M68K_INS_ROL) as i32 as i64),((4) as u8 as i64));
}
fn d68000_rol_ea(&mut self){
self.build_ea(((M68K_INS_ROL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_roxr_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ROXR) as i32 as i64),((1) as i32 as i64));
}
fn d68000_roxr_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ROXR) as i32 as i64),((2) as i32 as i64));
}
fn d68000_roxr_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ROXR) as i32 as i64),((4) as i32 as i64));
}
fn d68000_roxr_r_8(&mut self){
self.build_3bit_d(((M68K_INS_ROXR) as i32 as i64),((4) as i32 as i64));
}
fn d68000_roxr_r_16(&mut self){
self.build_r(((M68K_INS_ROXR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_roxr_r_32(&mut self){
self.build_r(((M68K_INS_ROXR) as i32 as i64),((4) as u8 as i64));
}
fn d68000_roxr_ea(&mut self){
self.build_ea(((M68K_INS_ROXR) as i32 as i64),((2) as u8 as i64));
}
fn d68000_roxl_s_8(&mut self){
self.build_3bit_d(((M68K_INS_ROXL) as i32 as i64),((1) as i32 as i64));
}
fn d68000_roxl_s_16(&mut self){
self.build_3bit_d(((M68K_INS_ROXL) as i32 as i64),((2) as i32 as i64));
}
fn d68000_roxl_s_32(&mut self){
self.build_3bit_d(((M68K_INS_ROXL) as i32 as i64),((4) as i32 as i64));
}
fn d68000_roxl_r_8(&mut self){
self.build_r(((M68K_INS_ROXL) as i32 as i64),((1) as u8 as i64));
}
fn d68000_roxl_r_16(&mut self){
self.build_r(((M68K_INS_ROXL) as i32 as i64),((2) as u8 as i64));
}
fn d68000_roxl_r_32(&mut self){
self.build_r(((M68K_INS_ROXL) as i32 as i64),((4) as u8 as i64));
}
fn d68000_roxl_ea(&mut self){
self.build_ea(((M68K_INS_ROXL) as i32 as i64),((2) as u8 as i64));
}
fn d68010_rtd(&mut self){
self.groups.push((M68K_GRP_RET) as u8);
if (i64::from((((self.cpu) & (((((((2) | (4))) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_RTD) as i32 as i64);let arg_1=((0) as i32 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_absolute_jump_with_immediate(arg_0,arg_1,arg_2)};
}
fn d68000_rte(&mut self){
self.groups.push((M68K_GRP_IRET) as u8);
self.id = M68K_INS_RTE;
}
fn d68020_rtm(&mut self){

let mut op:i64;
self.groups.push((M68K_GRP_RET) as u8);
if (i64::from((((self.cpu) & (4)))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_absolute_jump_with_immediate(((M68K_INS_RTM) as i32 as i64),((0) as i32 as i64),((0) as i32 as i64));

op = 0;
self.ops[op as usize].address_mode = M68K_AM_NONE;
self.ops[op as usize].kind = M68K_OP_REG;
if (((self.ir) & (0x00000008)))!=0 {
self.ops[op as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
} else {
self.ops[op as usize].set_reg(((M68K_REG_D0) + (((self.ir) & (7)))));
}
}
fn d68000_rtr(&mut self){
self.groups.push((M68K_GRP_RET) as u8);
self.id = M68K_INS_RTR;
}
fn d68000_rts(&mut self){
self.groups.push((M68K_GRP_RET) as u8);
self.id = M68K_INS_RTS;
}
fn d68000_sbcd_rr(&mut self){
self.build_rr(((M68K_INS_SBCD) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_sbcd_mm(&mut self){
{let arg_0=((M68K_INS_SBCD) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_mm(arg_0,arg_1,arg_2)};
}
fn d68000_scc(&mut self){
self.init(s_scc_lut[(((((self.ir) >> (8))) & (0xf))) as usize],1,1);
self.get_ea_mode_op(0,((self.ir) as u32 as i64),((1) as u32 as i64));
}
fn d68000_stop(&mut self){
{let arg_0=((M68K_INS_STOP) as i32 as i64);let arg_1=((0) as i32 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_absolute_jump_with_immediate(arg_0,arg_1,arg_2)};
}
fn d68000_sub_er_8(&mut self){
self.build_er_1(((M68K_INS_SUB) as i32 as i64),((1) as u8 as i64));
}
fn d68000_sub_er_16(&mut self){
self.build_er_1(((M68K_INS_SUB) as i32 as i64),((2) as u8 as i64));
}
fn d68000_sub_er_32(&mut self){
self.build_er_1(((M68K_INS_SUB) as i32 as i64),((4) as u8 as i64));
}
fn d68000_sub_re_8(&mut self){
self.build_re_1(((M68K_INS_SUB) as i32 as i64),((1) as u8 as i64));
}
fn d68000_sub_re_16(&mut self){
self.build_re_1(((M68K_INS_SUB) as i32 as i64),((2) as u8 as i64));
}
fn d68000_sub_re_32(&mut self){
self.build_re_1(((M68K_INS_SUB) as i32 as i64),((4) as u8 as i64));
}
fn d68000_suba_16(&mut self){
self.build_ea_a(((M68K_INS_SUBA) as i32 as i64),((2) as u8 as i64));
}
fn d68000_suba_32(&mut self){
self.build_ea_a(((M68K_INS_SUBA) as i32 as i64),((4) as u8 as i64));
}
fn d68000_subi_8(&mut self){
{let arg_0=((M68K_INS_SUBI) as i32 as i64);let arg_1=((1) as u8 as i64);let arg_2=((self.read(8)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_subi_16(&mut self){
{let arg_0=((M68K_INS_SUBI) as i32 as i64);let arg_1=((2) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_subi_32(&mut self){
{let arg_0=((M68K_INS_SUBI) as i32 as i64);let arg_1=((4) as u8 as i64);let arg_2=((self.read(32)) as i32 as i64);self.build_imm_ea(arg_0,arg_1,arg_2)};
}
fn d68000_subq_8(&mut self){
self.build_3bit_ea(((M68K_INS_SUBQ) as i32 as i64),((1) as i32 as i64));
}
fn d68000_subq_16(&mut self){
self.build_3bit_ea(((M68K_INS_SUBQ) as i32 as i64),((2) as i32 as i64));
}
fn d68000_subq_32(&mut self){
self.build_3bit_ea(((M68K_INS_SUBQ) as i32 as i64),((4) as i32 as i64));
}
fn d68000_subx_rr_8(&mut self){
self.build_rr(((M68K_INS_SUBX) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_subx_rr_16(&mut self){
self.build_rr(((M68K_INS_SUBX) as i32 as i64),((2) as u8 as i64),((0) as i32 as i64));
}
fn d68000_subx_rr_32(&mut self){
self.build_rr(((M68K_INS_SUBX) as i32 as i64),((4) as u8 as i64),((0) as i32 as i64));
}
fn d68000_subx_mm_8(&mut self){
self.build_mm(((M68K_INS_SUBX) as i32 as i64),((1) as u8 as i64),((0) as i32 as i64));
}
fn d68000_subx_mm_16(&mut self){
self.build_mm(((M68K_INS_SUBX) as i32 as i64),((2) as u8 as i64),((0) as i32 as i64));
}
fn d68000_subx_mm_32(&mut self){
self.build_mm(((M68K_INS_SUBX) as i32 as i64),((4) as u8 as i64),((0) as i32 as i64));
}
fn d68000_swap(&mut self){
self.build_d(((M68K_INS_SWAP) as i32 as i64),((0) as i32 as i64));
}
fn d68000_tas(&mut self){
self.build_ea(((M68K_INS_TAS) as i32 as i64),((1) as u8 as i64));
}
fn d68000_trap(&mut self){
self.build_absolute_jump_with_immediate(((M68K_INS_TRAP) as i32 as i64),((0) as i32 as i64),((((self.ir) & (0xf))) as i32 as i64));
}
fn d68020_trapcc_0(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_trap(((0) as i32 as i64),((0) as i32 as i64));
self.op_count = 0;
}
fn d68020_trapcc_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((2) as i32 as i64);let arg_1=((self.read(16)) as i32 as i64);self.build_trap(arg_0,arg_1)};
}
fn d68020_trapcc_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((4) as i32 as i64);let arg_1=((self.read(32)) as i32 as i64);self.build_trap(arg_0,arg_1)};
}
fn d68000_trapv(&mut self){
self.id = M68K_INS_TRAPV;
}
fn d68000_tst_8(&mut self){
self.build_ea(((M68K_INS_TST) as i32 as i64),((1) as u8 as i64));
}
fn d68020_tst_pcdi_8(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((1) as u8 as i64));
}
fn d68020_tst_pcix_8(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((1) as u8 as i64));
}
fn d68020_tst_i_8(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((1) as u8 as i64));
}
fn d68000_tst_16(&mut self){
self.build_ea(((M68K_INS_TST) as i32 as i64),((2) as u8 as i64));
}
fn d68020_tst_a_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((2) as u8 as i64));
}
fn d68020_tst_pcdi_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((2) as u8 as i64));
}
fn d68020_tst_pcix_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((2) as u8 as i64));
}
fn d68020_tst_i_16(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((2) as u8 as i64));
}
fn d68000_tst_32(&mut self){
self.build_ea(((M68K_INS_TST) as i32 as i64),((4) as u8 as i64));
}
fn d68020_tst_a_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((4) as u8 as i64));
}
fn d68020_tst_pcdi_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((4) as u8 as i64));
}
fn d68020_tst_pcix_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((4) as u8 as i64));
}
fn d68020_tst_i_32(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

self.build_ea(((M68K_INS_TST) as i32 as i64),((4) as u8 as i64));
}
fn d68000_unlk(&mut self){
let mut op:i64;
self.init(M68K_INS_UNLK,1,0);
op = 0;
self.ops[op as usize].address_mode = M68K_AM_REG_DIRECT_ADDR;
self.ops[op as usize].set_reg(((M68K_REG_A0) + (((self.ir) & (7)))));
}
fn d68020_unpk_rr(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_UNPK) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_rr(arg_0,arg_1,arg_2)};
}
fn d68020_unpk_mm(&mut self){
if (i64::from((((self.cpu) & (((((4) | (8))) | (16)))))==0))!=0 {
self.d68000_invalid();
return;
}

{let arg_0=((M68K_INS_UNPK) as i32 as i64);let arg_1=((0) as u8 as i64);let arg_2=((self.read(16)) as i32 as i64);self.build_mm(arg_0,arg_1,arg_2)};
}
pub(super) fn execute(&mut self, recipe:u16) { match recipe {
0=>self.d68000_1010(),
1=>self.d68000_1111(),
2=>self.d68000_abcd_mm(),
3=>self.d68000_abcd_rr(),
4=>self.d68000_add_er_16(),
5=>self.d68000_add_er_32(),
6=>self.d68000_add_er_8(),
7=>self.d68000_add_re_16(),
8=>self.d68000_add_re_32(),
9=>self.d68000_add_re_8(),
10=>self.d68000_adda_16(),
11=>self.d68000_adda_32(),
12=>self.d68000_addi_16(),
13=>self.d68000_addi_32(),
14=>self.d68000_addi_8(),
15=>self.d68000_addq_16(),
16=>self.d68000_addq_32(),
17=>self.d68000_addq_8(),
18=>self.d68000_addx_mm_16(),
19=>self.d68000_addx_mm_32(),
20=>self.d68000_addx_mm_8(),
21=>self.d68000_addx_rr_16(),
22=>self.d68000_addx_rr_32(),
23=>self.d68000_addx_rr_8(),
24=>self.d68000_and_er_16(),
25=>self.d68000_and_er_32(),
26=>self.d68000_and_er_8(),
27=>self.d68000_and_re_16(),
28=>self.d68000_and_re_32(),
29=>self.d68000_and_re_8(),
30=>self.d68000_andi_16(),
31=>self.d68000_andi_32(),
32=>self.d68000_andi_8(),
33=>self.d68000_andi_to_ccr(),
34=>self.d68000_andi_to_sr(),
35=>self.d68000_asl_ea(),
36=>self.d68000_asl_r_16(),
37=>self.d68000_asl_r_32(),
38=>self.d68000_asl_r_8(),
39=>self.d68000_asl_s_16(),
40=>self.d68000_asl_s_32(),
41=>self.d68000_asl_s_8(),
42=>self.d68000_asr_ea(),
43=>self.d68000_asr_r_16(),
44=>self.d68000_asr_r_32(),
45=>self.d68000_asr_r_8(),
46=>self.d68000_asr_s_16(),
47=>self.d68000_asr_s_32(),
48=>self.d68000_asr_s_8(),
49=>self.d68000_bcc_16(),
50=>self.d68000_bcc_8(),
51=>self.d68000_bchg_r(),
52=>self.d68000_bchg_s(),
53=>self.d68000_bclr_r(),
54=>self.d68000_bclr_s(),
55=>self.d68000_bra_16(),
56=>self.d68000_bra_8(),
57=>self.d68000_bset_r(),
58=>self.d68000_bset_s(),
59=>self.d68000_bsr_16(),
60=>self.d68000_bsr_8(),
61=>self.d68000_btst_r(),
62=>self.d68000_btst_s(),
63=>self.d68000_chk_16(),
64=>self.d68000_clr_16(),
65=>self.d68000_clr_32(),
66=>self.d68000_clr_8(),
67=>self.d68000_cmp_16(),
68=>self.d68000_cmp_32(),
69=>self.d68000_cmp_8(),
70=>self.d68000_cmpa_16(),
71=>self.d68000_cmpa_32(),
72=>self.d68000_cmpi_16(),
73=>self.d68000_cmpi_32(),
74=>self.d68000_cmpi_8(),
75=>self.d68000_cmpm_16(),
76=>self.d68000_cmpm_32(),
77=>self.d68000_cmpm_8(),
78=>self.d68000_dbcc(),
79=>self.d68000_dbra(),
80=>self.d68000_divs(),
81=>self.d68000_divu(),
82=>self.d68000_eor_16(),
83=>self.d68000_eor_32(),
84=>self.d68000_eor_8(),
85=>self.d68000_eori_16(),
86=>self.d68000_eori_32(),
87=>self.d68000_eori_8(),
88=>self.d68000_eori_to_ccr(),
89=>self.d68000_eori_to_sr(),
90=>self.d68000_exg_aa(),
91=>self.d68000_exg_da(),
92=>self.d68000_exg_dd(),
93=>self.d68000_ext_16(),
94=>self.d68000_ext_32(),
95=>self.d68000_illegal(),
96=>self.d68000_invalid(),
97=>self.d68000_jmp(),
98=>self.d68000_jsr(),
99=>self.d68000_lea(),
100=>self.d68000_link_16(),
101=>self.d68000_lsl_ea(),
102=>self.d68000_lsl_r_16(),
103=>self.d68000_lsl_r_32(),
104=>self.d68000_lsl_r_8(),
105=>self.d68000_lsl_s_16(),
106=>self.d68000_lsl_s_32(),
107=>self.d68000_lsl_s_8(),
108=>self.d68000_lsr_ea(),
109=>self.d68000_lsr_r_16(),
110=>self.d68000_lsr_r_32(),
111=>self.d68000_lsr_r_8(),
112=>self.d68000_lsr_s_16(),
113=>self.d68000_lsr_s_32(),
114=>self.d68000_lsr_s_8(),
115=>self.d68000_move_16(),
116=>self.d68000_move_32(),
117=>self.d68000_move_8(),
118=>self.d68000_move_fr_sr(),
119=>self.d68000_move_fr_usp(),
120=>self.d68000_move_to_ccr(),
121=>self.d68000_move_to_sr(),
122=>self.d68000_move_to_usp(),
123=>self.d68000_movea_16(),
124=>self.d68000_movea_32(),
125=>self.d68000_movem_er_16(),
126=>self.d68000_movem_er_32(),
127=>self.d68000_movem_pd_16(),
128=>self.d68000_movem_pd_32(),
129=>self.d68000_movem_re_16(),
130=>self.d68000_movem_re_32(),
131=>self.d68000_movep_er_16(),
132=>self.d68000_movep_er_32(),
133=>self.d68000_movep_re_16(),
134=>self.d68000_movep_re_32(),
135=>self.d68000_moveq(),
136=>self.d68000_muls(),
137=>self.d68000_mulu(),
138=>self.d68000_nbcd(),
139=>self.d68000_neg_16(),
140=>self.d68000_neg_32(),
141=>self.d68000_neg_8(),
142=>self.d68000_negx_16(),
143=>self.d68000_negx_32(),
144=>self.d68000_negx_8(),
145=>self.d68000_nop(),
146=>self.d68000_not_16(),
147=>self.d68000_not_32(),
148=>self.d68000_not_8(),
149=>self.d68000_or_er_16(),
150=>self.d68000_or_er_32(),
151=>self.d68000_or_er_8(),
152=>self.d68000_or_re_16(),
153=>self.d68000_or_re_32(),
154=>self.d68000_or_re_8(),
155=>self.d68000_ori_16(),
156=>self.d68000_ori_32(),
157=>self.d68000_ori_8(),
158=>self.d68000_ori_to_ccr(),
159=>self.d68000_ori_to_sr(),
160=>self.d68000_pea(),
161=>self.d68000_reset(),
162=>self.d68000_rol_ea(),
163=>self.d68000_rol_r_16(),
164=>self.d68000_rol_r_32(),
165=>self.d68000_rol_r_8(),
166=>self.d68000_rol_s_16(),
167=>self.d68000_rol_s_32(),
168=>self.d68000_rol_s_8(),
169=>self.d68000_ror_ea(),
170=>self.d68000_ror_r_16(),
171=>self.d68000_ror_r_32(),
172=>self.d68000_ror_r_8(),
173=>self.d68000_ror_s_16(),
174=>self.d68000_ror_s_32(),
175=>self.d68000_ror_s_8(),
176=>self.d68000_roxl_ea(),
177=>self.d68000_roxl_r_16(),
178=>self.d68000_roxl_r_32(),
179=>self.d68000_roxl_r_8(),
180=>self.d68000_roxl_s_16(),
181=>self.d68000_roxl_s_32(),
182=>self.d68000_roxl_s_8(),
183=>self.d68000_roxr_ea(),
184=>self.d68000_roxr_r_16(),
185=>self.d68000_roxr_r_32(),
186=>self.d68000_roxr_r_8(),
187=>self.d68000_roxr_s_16(),
188=>self.d68000_roxr_s_32(),
189=>self.d68000_roxr_s_8(),
190=>self.d68000_rte(),
191=>self.d68000_rtr(),
192=>self.d68000_rts(),
193=>self.d68000_sbcd_mm(),
194=>self.d68000_sbcd_rr(),
195=>self.d68000_scc(),
196=>self.d68000_stop(),
197=>self.d68000_sub_er_16(),
198=>self.d68000_sub_er_32(),
199=>self.d68000_sub_er_8(),
200=>self.d68000_sub_re_16(),
201=>self.d68000_sub_re_32(),
202=>self.d68000_sub_re_8(),
203=>self.d68000_suba_16(),
204=>self.d68000_suba_32(),
205=>self.d68000_subi_16(),
206=>self.d68000_subi_32(),
207=>self.d68000_subi_8(),
208=>self.d68000_subq_16(),
209=>self.d68000_subq_32(),
210=>self.d68000_subq_8(),
211=>self.d68000_subx_mm_16(),
212=>self.d68000_subx_mm_32(),
213=>self.d68000_subx_mm_8(),
214=>self.d68000_subx_rr_16(),
215=>self.d68000_subx_rr_32(),
216=>self.d68000_subx_rr_8(),
217=>self.d68000_swap(),
218=>self.d68000_tas(),
219=>self.d68000_trap(),
220=>self.d68000_trapv(),
221=>self.d68000_tst_16(),
222=>self.d68000_tst_32(),
223=>self.d68000_tst_8(),
224=>self.d68000_unlk(),
225=>self.d68010_bkpt(),
226=>self.d68010_move_fr_ccr(),
227=>self.d68010_movec(),
228=>self.d68010_moves_16(),
229=>self.d68010_moves_32(),
230=>self.d68010_moves_8(),
231=>self.d68010_rtd(),
232=>self.d68020_bcc_32(),
233=>self.d68020_bfchg(),
234=>self.d68020_bfclr(),
235=>self.d68020_bfexts(),
236=>self.d68020_bfextu(),
237=>self.d68020_bfffo(),
238=>self.d68020_bfins(),
239=>self.d68020_bfset(),
240=>self.d68020_bftst(),
241=>self.d68020_bra_32(),
242=>self.d68020_bsr_32(),
243=>self.d68020_callm(),
244=>self.d68020_cas2_16(),
245=>self.d68020_cas2_32(),
246=>self.d68020_cas_16(),
247=>self.d68020_cas_32(),
248=>self.d68020_cas_8(),
249=>self.d68020_chk2_cmp2_16(),
250=>self.d68020_chk2_cmp2_32(),
251=>self.d68020_chk2_cmp2_8(),
252=>self.d68020_chk_32(),
253=>self.d68020_cmpi_pcdi_16(),
254=>self.d68020_cmpi_pcdi_32(),
255=>self.d68020_cmpi_pcdi_8(),
256=>self.d68020_cmpi_pcix_16(),
257=>self.d68020_cmpi_pcix_32(),
258=>self.d68020_cmpi_pcix_8(),
259=>self.d68020_cpbcc_16(),
260=>self.d68020_cpbcc_32(),
261=>self.d68020_cpdbcc(),
262=>self.d68020_cpgen(),
263=>self.d68020_cprestore(),
264=>self.d68020_cpsave(),
265=>self.d68020_cpscc(),
266=>self.d68020_cptrapcc_0(),
267=>self.d68020_cptrapcc_16(),
268=>self.d68020_cptrapcc_32(),
269=>self.d68020_divl(),
270=>self.d68020_extb_32(),
271=>self.d68020_link_32(),
272=>self.d68020_mull(),
273=>self.d68020_pack_mm(),
274=>self.d68020_pack_rr(),
275=>self.d68020_rtm(),
276=>self.d68020_trapcc_0(),
277=>self.d68020_trapcc_16(),
278=>self.d68020_trapcc_32(),
279=>self.d68020_tst_a_16(),
280=>self.d68020_tst_a_32(),
281=>self.d68020_tst_i_16(),
282=>self.d68020_tst_i_32(),
283=>self.d68020_tst_i_8(),
284=>self.d68020_tst_pcdi_16(),
285=>self.d68020_tst_pcdi_32(),
286=>self.d68020_tst_pcdi_8(),
287=>self.d68020_tst_pcix_16(),
288=>self.d68020_tst_pcix_32(),
289=>self.d68020_tst_pcix_8(),
290=>self.d68020_unpk_mm(),
291=>self.d68020_unpk_rr(),
292=>self.d68040_cinv(),
293=>self.d68040_cpush(),
294=>self.d68040_move16_ai_al(),
295=>self.d68040_move16_al_ai(),
296=>self.d68040_move16_al_pi(),
297=>self.d68040_move16_pi_al(),
298=>self.d68040_move16_pi_pi(),
_=>unreachable!(),
}}
}
