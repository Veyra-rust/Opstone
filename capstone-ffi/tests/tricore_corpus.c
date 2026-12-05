// Public-client oracle for the seven Infineon profiles and the default common mode.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void registers(const uint16_t *items, size_t count) {
  for (size_t j = 0; j < count; j++)
    printf("%u,", items[j]);
}

static void record(csh handle, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic, i->op_str);
  for (unsigned j = 0; j < i->size; j++) printf("%02x", i->bytes[j]);
  if (!i->id || !i->detail) return;
  const cs_detail *d = i->detail;
  const char *name = cs_insn_name(handle, i->id);
  printf("|%s|", name ? name : "");
  for (unsigned j = 0; j < d->groups_count; j++) {
    const char *s = cs_group_name(handle, d->groups[j]);
    printf("%u=%s,", d->groups[j], s ? s : "");
  }
  putchar('|'); registers(d->regs_read,d->regs_read_count);
  putchar('|'); registers(d->regs_write,d->regs_write_count);
  cs_regs read, written; uint8_t nr=0, nw=0;
  cs_err status = cs_regs_access(handle, i, read, &nr, written, &nw);
  printf("|%u:%u|",status,cs_errno(handle));
  registers(read,nr); putchar('|'); registers(written,nw);
  const cs_tricore *tc=&d->tricore;
  printf("|%u|",tc->update_flags);
  for(unsigned j=0;j<tc->op_count;++j) {
    const cs_tricore_op *op=&tc->operands[j];
    printf("%u/%u:",op->type,op->access);
    if(op->type==TRICORE_OP_REG) printf("%u=%s",op->reg,cs_reg_name(handle,op->reg));
    if(op->type==TRICORE_OP_IMM) printf("%d",op->imm);
    if(op->type==TRICORE_OP_MEM) printf("%u/%d",op->mem.base,op->mem.disp);
    putchar(',');
  }
  putchar('|');
  for (unsigned k=1;k<=3;k++) {
    int n=cs_op_count(handle,i,k);
    printf("%d:%d,",n,cs_op_index(handle,i,k,n?n:1));
  }
}
#include "stream_corpus.h"
int main(void) {
  const cs_mode modes[]={0,2,4,8,16,32,64,128,6,128,2,128};
  csh h=0;
  if(cs_open(CS_ARCH_TRICORE, CS_MODE_BIG_ENDIAN,&h)!=CS_ERR_MODE ||
     cs_open(CS_ARCH_TRICORE, 2,&h)!=CS_ERR_OK ||
     cs_option(h,CS_OPT_MODE,128)!=CS_ERR_OK ||
     cs_option(h,CS_OPT_MODE,CS_MODE_BIG_ENDIAN)!=CS_ERR_OPTION ||
     cs_option(h,CS_OPT_SYNTAX,CS_OPT_SYNTAX_MOTOROLA)!=CS_ERR_OK) return EXIT_FAILURE;
  cs_close(&h);
  return run_stream_modes(CS_ARCH_TRICORE,modes,12,10,record);
}
