// Feed fixed-size binary requests from check_bpf.py to the public C API.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>

static void registers(const cs_regs values, unsigned n) {
  for (unsigned j = 0; j < n; ++j)
    printf("%u,", values[j]);
}
static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic,
         i->op_str);
  for (unsigned j = 0; j < i->size; ++j)
    printf("%02x", i->bytes[j]);
  if (!i->id)
    return;
  const cs_detail *d = i->detail;
  const char *name = cs_insn_name(h, i->id);
  printf("|%s|", name ? name : "");
  for (unsigned j = 0; j < d->groups_count; ++j)
    printf("%u=%s,", d->groups[j], cs_group_name(h, d->groups[j]));
  putchar('|');
  registers(d->regs_read, d->regs_read_count);
  putchar('|');
  registers(d->regs_write, d->regs_write_count);
  cs_regs read, write;
  uint8_t nread = 0, nwrite = 0;
  if (cs_regs_access(h, i, read, &nread, write, &nwrite) != CS_ERR_OK)
    exit(EXIT_FAILURE);
  putchar('|');
  registers(read, nread);
  putchar('|');
  registers(write, nwrite);
  putchar('|');
  for (unsigned j = 0; j < d->bpf.op_count; ++j) {
    const cs_bpf_op *o = &d->bpf.operands[j];
    printf("%u:", o->type);
    switch (o->type) {
    case BPF_OP_REG:
      printf("%u=%s:%u", o->reg, cs_reg_name(h, o->reg), o->access);
      break;
    case BPF_OP_IMM:
      printf("%" PRIx64, o->imm);
      break;
    case BPF_OP_OFF:
      printf("%x", o->off);
      break;
    case BPF_OP_MEM:
      printf("%u:%x", o->mem.base, o->mem.disp);
      break;
    case BPF_OP_MMEM:
      printf("%x", o->mmem);
      break;
    case BPF_OP_MSH:
      printf("%x", o->msh);
      break;
    case BPF_OP_EXT:
      printf("%x", o->ext);
      break;
    default:
      exit(EXIT_FAILURE);
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = BPF_OP_REG; t <= BPF_OP_EXT; ++t) {
    int count = cs_op_count(h, i, t);
    if (count > 0)
      printf("%u:%d:%d,", t, count, cs_op_index(h, i, t, count));
  }
  // Non-register access is unassigned in BPFInstPrinter.c. Report it
  // separately so ordinary and zero-initialized C builds can be compared.
  putchar('|');
  for (unsigned j = 0; j < d->bpf.op_count; ++j) {
    if (d->bpf.operands[j].type != BPF_OP_REG)
      printf("%u,", d->bpf.operands[j].access);
  }
}
#include "stream_corpus.h"

int main(void) {
  const cs_mode modes[] = {CS_MODE_BPF_CLASSIC, CS_MODE_BPF_EXTENDED,
                           CS_MODE_BIG_ENDIAN,
                           CS_MODE_BIG_ENDIAN | CS_MODE_BPF_EXTENDED};
  return run_stream_corpus(CS_ARCH_BPF, modes, 4, record);
}
