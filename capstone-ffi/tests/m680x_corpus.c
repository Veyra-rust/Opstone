// Public ABI observations from one C client linked separately to each
// implementation.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|", i->id, i->size, i->address, i->mnemonic);
  // Escape the architecture's operand delimiter in the line protocol.
  for (const char *s = i->op_str; *s; s++)
    putchar(*s == ';' ? '~' : *s);
  putchar('|');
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
  for (unsigned j = 0; j < d->regs_read_count; ++j)
    printf("%u,", d->regs_read[j]);
  putchar('|');
  for (unsigned j = 0; j < d->regs_write_count; ++j)
    printf("%u,", d->regs_write[j]);
  cs_regs read, write;
  uint8_t nr = 0, nw = 0;
  const cs_err err = cs_regs_access(h, i, read, &nr, write, &nw);
  printf("|%u:%u:", err, cs_errno(h));
  for (unsigned n = 0; n < nr; n++)
    printf("%u,", read[n]);
  putchar(':');
  for (unsigned n = 0; n < nw; n++)
    printf("%u,", write[n]);
  printf("|%u|", d->m680x.flags);
  for (unsigned n = 0; n < d->m680x.op_count; n++) {
    const cs_m680x_op *o = &d->m680x.operands[n];
    printf("%u:%u:%u:", o->type, o->size, o->access);
    switch (o->type) {
    case M680X_OP_REGISTER:
      printf("%u=%s", o->reg, cs_reg_name(h, o->reg));
      break;
    case M680X_OP_IMMEDIATE:
      printf("%d", o->imm);
      break;
    case M680X_OP_DIRECT:
      printf("%u", o->direct_addr);
      break;
    case M680X_OP_CONSTANT:
      printf("%u", o->const_val);
      break;
    case M680X_OP_RELATIVE:
      printf("%u:%d", o->rel.address, o->rel.offset);
      break;
    case M680X_OP_EXTENDED:
      printf("%u:%u", o->ext.address, o->ext.indirect);
      break;
    case M680X_OP_INDEXED:
      printf("%u:%u:%d:%u:%u:%d:%u", o->idx.base_reg, o->idx.offset_reg,
             o->idx.offset, o->idx.offset_addr, o->idx.offset_bits,
             o->idx.inc_dec, o->idx.flags);
      break;
    default:
      break;
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = M680X_OP_REGISTER; t <= M680X_OP_CONSTANT; ++t) {
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"

int main(void) {
  const cs_mode modes[] = {CS_MODE_M680X_6301,  CS_MODE_M680X_6309,
                           CS_MODE_M680X_6800,  CS_MODE_M680X_6801,
                           CS_MODE_M680X_6805,  CS_MODE_M680X_6808,
                           CS_MODE_M680X_6809,  CS_MODE_M680X_6811,
                           CS_MODE_M680X_CPU12, CS_MODE_M680X_HCS08};
  csh h = 0;
  if (cs_open(CS_ARCH_M680X, 0, &h) != CS_ERR_MODE ||
      cs_open(CS_ARCH_M680X, CS_MODE_BIG_ENDIAN, &h) != CS_ERR_MODE ||
      cs_open(CS_ARCH_M680X, modes[0] | modes[1], &h) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, 0) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, CS_MODE_BIG_ENDIAN) != CS_ERR_OPTION ||
      cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_ATT) != CS_ERR_OK)
    return EXIT_FAILURE;
  cs_close(&h);
  return run_stream_corpus(CS_ARCH_M680X, modes, 10, record);
}
