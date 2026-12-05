// Read records through the stable C header, including every public effective-address field.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void regs(csh h, const uint16_t *list,size_t count) {
  for (size_t n=0;n<count;n++){
    const char *name=cs_reg_name(h,list[n]);
    printf("%u=%s,",list[n],name?name:"");
  }
}
static void record(csh h,const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|",i->id,i->size,i->address,i->mnemonic,i->op_str);
  for (unsigned j=0;j<i->size;j++) printf("%02x",i->bytes[j]);
  if (!i->detail || (!i->id && strcmp(i->mnemonic,"dc.w"))) return;
  const char *name=cs_insn_name(h,i->id);
  printf("|%s|",name?name:"");
  cs_detail *d=i->detail;
  for(unsigned j=0;j<d->groups_count;j++){
    const char *s=cs_group_name(h,d->groups[j]);printf("%u=%s,",d->groups[j],s?s:"");
  }
  putchar('|');regs(h,d->regs_read,d->regs_read_count);
  putchar('|');regs(h,d->regs_write,d->regs_write_count);
  const cs_m68k *m=&d->m68k;
  printf("|%u/%u|",m->op_size.type,m->op_size.cpu_size);
  for(unsigned j=0;j<m->op_count;j++) {
    const cs_m68k_op *o=&m->operands[j];
    printf("%u:%u:%" PRIx64 ":%u:%u:%u:%u:%u:%d:%u:%u:%u:%u:%u:%d:%u:%u,",
        o->type,o->address_mode,o->imm,o->mem.base_reg,o->mem.index_reg,o->mem.in_base_reg,
        o->mem.in_disp,o->mem.out_disp,o->mem.disp,o->mem.scale,o->mem.bitfield,o->mem.width,
        o->mem.offset,o->mem.index_size,o->br_disp.disp,o->br_disp.disp_size,o->register_bits);
  }
  putchar('|');
  cs_regs r,w;uint8_t nr=0,nw=0;
  cs_err err=cs_regs_access(h,i,r,&nr,w,&nw);
  printf("%u:%u",err,cs_errno(h));
  for(unsigned k=1;k<=8;k++) {
    int n=cs_op_count(h,i,k);printf(",%d:%d",n,cs_op_index(h,i,k,n>0?n:1));
  }
}
#include "stream_corpus.h"
int main(void){
  cs_mode modes[16]={0,2,4,8,16,32,64,126};
  for(unsigned i=0;i<8;i++)modes[i+8]=modes[i]|CS_MODE_BIG_ENDIAN;
  csh h=0;
  if(cs_open(CS_ARCH_M68K,1,&h)!=CS_ERR_MODE ||
    cs_open(CS_ARCH_M68K,0,&h)!=CS_ERR_OK || cs_option(h,CS_OPT_MODE,64)!=CS_ERR_OK ||
    cs_option(h,CS_OPT_MODE,1)!=CS_ERR_OPTION || cs_option(h,CS_OPT_SYNTAX,100)!=CS_ERR_OK)return EXIT_FAILURE;
  cs_close(&h);
  return run_stream_corpus(CS_ARCH_M68K,modes,16,record);
}
