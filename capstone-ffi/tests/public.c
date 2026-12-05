/* C integration controls, compiled against the unmodified 5.0.9 header. */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <capstone/capstone.h>

static size_t skip(const uint8_t *code, size_t size, size_t offset, void *context) {
    assert(code && offset < size);
    (*(unsigned *)context)++;
    return 1;
}

static void check_bulk(void) {
    csh h = 0;
    uint8_t code[] = {0x48,0x89,0xe5,0x75,0xfb};
    cs_insn *rows = NULL;
    assert(cs_open(CS_ARCH_X86, CS_MODE_64, &h) == CS_ERR_OK);
    assert(cs_option(h, CS_OPT_DETAIL, CS_OPT_ON) == CS_ERR_OK);
    size_t n = cs_disasm(h, code, sizeof(code), 0x2000, 0, &rows);
    assert(n == 2 && rows[0].id == X86_INS_MOV && rows[1].id == X86_INS_JNE);
    assert(rows[0].size == 3 && rows[1].address == 0x2003 && !strcmp(rows[0].op_str, "rbp, rsp"));
    assert(rows[0].detail->x86.operands[0].reg == X86_REG_RBP);
    assert(cs_op_count(h,&rows[0],X86_OP_REG) == 2 && cs_op_index(h,&rows[0],X86_OP_REG,2) == 1);
    assert(!strcmp(cs_insn_name(h,rows[1].id),"jne"));
    assert(cs_insn_group(h,&rows[1],CS_GRP_JUMP));
    cs_regs read, written;
    uint8_t nr=0,nw=0;
    assert(cs_regs_access(h,&rows[0],read,&nr,written,&nw) == CS_ERR_OK);
    assert(nr == 1 && nw == 1 && read[0] == X86_REG_RSP && written[0] == X86_REG_RBP);
    assert(!strcmp(cs_reg_name(h,written[0]),"rbp"));
    cs_free(rows,n);
    assert(cs_close(&h) == CS_ERR_OK && h == 0);
}

static void check_iterator(void) {
    csh h;
    assert(cs_open(CS_ARCH_ARM64,CS_MODE_BIG_ENDIAN,&h)==CS_ERR_OK);
    assert(cs_option(h,CS_OPT_DETAIL,CS_OPT_ON)==CS_ERR_OK);
    cs_insn *slot=cs_malloc(h);
    const uint8_t buffer[]={0x91,0x00,0x04,0x20,0xd6,0x5f,0x03,0xc0,0x00};
    const uint8_t *cursor=buffer;
    uint64_t address=0x4000;
    size_t len=sizeof(buffer);
    assert(slot && cs_disasm_iter(h,&cursor,&len,&address,slot));
    assert(slot->id==ARM64_INS_ADD && slot->size==4 && len==5);
    assert(!memcmp(slot->bytes,buffer,4) && slot->detail->arm64.op_count==3);
    assert(slot->detail->arm64.operands[0].reg == ARM64_REG_X0);
    assert(slot->detail->arm64.operands[1].reg == ARM64_REG_X1);
    assert(slot->detail->arm64.operands[2].imm == 1);
    assert(cs_disasm_iter(h,&cursor,&len,&address,slot) && slot->id==ARM64_INS_RET);
    assert(!cs_disasm_iter(h,&cursor,&len,&address,slot) && len==1 && address==0x4008);
    cs_free(slot,1);cs_close(&h);
}

static void check_skip(void) {
    csh h;
    cs_insn *rows=NULL;
    const uint8_t data[]={0xff};
    unsigned calls=0;
    cs_opt_skipdata opts={"db",skip,&calls};
    assert(cs_open(CS_ARCH_X86,CS_MODE_32,&h)==CS_ERR_OK);
    assert(cs_option(h,CS_OPT_SKIPDATA,CS_OPT_ON)==CS_ERR_OK);
    assert(cs_option(h,CS_OPT_SKIPDATA_SETUP,(size_t)&opts)==CS_ERR_OK);
    assert(cs_disasm(h,data,sizeof(data),0,0,&rows)==1);
    assert(calls==1 && rows->id==0 && rows->size==1 && !strcmp(rows->mnemonic,"db") && !strcmp(rows->op_str,"0xff"));
    cs_free(rows,1);cs_close(&h);
}

static size_t skip_block(const uint8_t *code,size_t size,size_t offset,void *unused) {
    (void)unused;
    return code && size-offset>=32 ? 32 : 0;
}

static void long_records(void) {
    csh handle;
    uint8_t code[34];
    for(unsigned n=0;n<sizeof(code);n++) code[n]=(uint8_t)n;
    code[0]=0x7f; /* PUSH32 */
    code[33]=0;   /* STOP, with public ID zero */
    assert(cs_open(CS_ARCH_EVM,CS_MODE_LITTLE_ENDIAN,&handle)==CS_ERR_OK);
    cs_insn *records=NULL;
    assert(cs_disasm(handle,code,sizeof(code),0x8000,0,&records)==2);
    assert(records[0].size==24 && !memcmp(records[0].bytes,code+9,24));
    assert(records[1].address==0x8021 && !strcmp(records[1].mnemonic,"stop"));
    cs_free(records,2);
    assert(cs_option(handle,CS_OPT_DETAIL,CS_OPT_ON)==CS_ERR_OK);
    assert(cs_disasm(handle,code,sizeof(code),0,0,&records)==2);
    cs_regs rd, wr;
    uint8_t nr=0,nw=0;
    assert(cs_regs_access(handle,records,rd,&nr,wr,&nw)==CS_ERR_ARCH && cs_errno(handle)==CS_ERR_ARCH);
    cs_free(records,2);cs_close(&handle);
    code[0]=code[1]=0xff;code[32]=0x90;
    cs_opt_skipdata setup={"db",skip_block,NULL};
    assert(cs_open(CS_ARCH_X86,CS_MODE_32,&handle)==CS_ERR_OK);
    assert(cs_option(handle,CS_OPT_SKIPDATA,CS_OPT_ON)==CS_ERR_OK);
    assert(cs_option(handle,CS_OPT_SKIPDATA_SETUP,(size_t)&setup)==CS_ERR_OK);
    cs_insn *slot=cs_malloc(handle);
    size_t size=33;
    uint64_t pc=0x1234;
    const uint8_t *cursor=code;
    assert(cs_disasm_iter(handle,&cursor,&size,&pc,slot));
    assert(size==1 && pc==0x1254 && slot->size==24 && !memcmp(slot->bytes,code,24));
    assert(cs_disasm_iter(handle,&cursor,&size,&pc,slot) && slot->id==X86_INS_NOP);
    cs_free(slot,1);
    assert(cs_disasm(handle,code,33,0x1234,0,&records)==2 && records[1].address==0x1254);
    cs_free(records,2);cs_close(&handle);
}

int main(void) {
    bool all = true;
    for (int arch = 0; arch < CS_ARCH_MAX; ++arch)
        all = all && cs_support(arch);
    assert(cs_support(CS_ARCH_ALL) == all);
    assert(!cs_support(CS_ARCH_MAX) && !cs_support(-1));
    int major=0, minor=0;
    assert(cs_version(&major,&minor)==0x500 && major==5 && minor==0);
    check_bulk();check_iterator();check_skip();long_records();
    puts("ABI, allocation, iteration, stable operands, names, groups, register access and skip-data passed");
    return 0;
}
