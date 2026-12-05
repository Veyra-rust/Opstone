// Stateful public option, allocator, mnemonic and operand-query observations.
#include <assert.h>
#include <capstone/capstone.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned allocations, releases;
static int observe;
static void *hook_malloc(size_t n) {
  if (observe)
    ++allocations;
  return malloc(n);
}
static void hook_free(void *p) {
  if (p && observe)
    ++releases;
  free(p);
}

static void across_architectures(unsigned mask) {
  static const cs_mode modes[] = {0,
                                  0,
                                  CS_MODE_MIPS32,
                                  CS_MODE_64,
                                  CS_MODE_32,
                                  CS_MODE_BIG_ENDIAN,
                                  0,
                                  0,
                                  CS_MODE_M68K_000,
                                  0,
                                  CS_MODE_M680X_6809,
                                  0,
                                  0,
                                  0,
                                  0,
                                  CS_MODE_RISCV32,
                                  0,
                                  CS_MODE_TRICORE_162};
  for (unsigned arch = 0; arch < sizeof modes / sizeof modes[0]; arch++) {
    if (!(mask & (1u << arch)))
      continue;
    csh h = 0;
    assert(cs_open((cs_arch)arch, modes[arch], &h) == CS_ERR_OK);
    unsigned opts[] = {CS_OPT_SYNTAX,
                       CS_OPT_NO_BRANCH_OFFSET,
                       CS_OPT_DETAIL,
                       CS_OPT_UNSIGNED,
                       CS_OPT_MODE,
                       0,
                       99};
    unsigned values[] = {0, 1, 2, 3, 4, 5, 0xffffffffu};
    for (unsigned j = 0; j < sizeof opts / sizeof opts[0]; j++)
      for (unsigned k = 0; k < sizeof values / sizeof values[0]; k++) {
        cs_err result = cs_option(h, (cs_opt_type)opts[j], values[k]);
        printf("opt %u %u %u %u %u\n", arch, opts[j], values[k], result,
               cs_errno(h));
      }
    cs_close(&h);
  }
  csh h = 0;
  for (unsigned arch = CS_ARCH_EVM; arch <= CS_ARCH_WASM; arch += 2) {
    cs_err result = cs_open((cs_arch)arch, (cs_mode)0xabcd, &h);
    printf("unmasked %u %d\n", arch, result);
    if (!result)
      cs_close(&h);
  }
}
static void set_name(csh h, unsigned id, const char *name) {
  cs_opt_mnem m = {id, name};
  observe = 1;
  allocations = releases = 0;
  assert(cs_option(h, CS_OPT_MNEMONIC, (size_t)&m) == CS_ERR_OK);
  observe = 0;
  printf("mnemonic memory %d %u %u\n", name != NULL, allocations, releases);
}
static void show(csh h, const uint8_t *b, size_t n) {
  cs_insn *rows = NULL;
  size_t count = cs_disasm(h, b, n, 0x1000, 1, &rows);
  if (count) {
    printf("row %s %s %u\n", rows[0].mnemonic, rows[0].op_str, rows[0].size);
    cs_free(rows, count);
  } else
    puts("stop");
}
static void names_and_skip(void) {
  csh h;
  assert(cs_open(CS_ARCH_SH, 0, &h) == CS_ERR_OK);
  const uint8_t mov[] = {0x36, 0x64};
  char alt[] = "fetch";
  set_name(h, 0, "ignored");
  set_name(h, SH_INS_MOV, alt);
  alt[0] = 'x';
  show(h, mov, 2);
  set_name(h, SH_INS_MOV, "W");
  show(h, mov, 2);
  set_name(h, SH_INS_MOV, "1234567890123456789012345678901234567890");
  show(h, mov, 2);
  set_name(h, SH_INS_MOV, NULL);
  show(h, mov, 2);
  set_name(h, SH_INS_MOV, NULL);
  cs_close(&h);
  assert(cs_open(CS_ARCH_ARM, 0, &h) == CS_ERR_OK);
  assert(!cs_option(h, CS_OPT_SKIPDATA, CS_OPT_ON));
  assert(!cs_option(h, CS_OPT_MODE, CS_MODE_THUMB));
  char label[] = "data";
  cs_opt_skipdata setup = {label, NULL, NULL};
  assert(!cs_option(h, CS_OPT_SKIPDATA_SETUP, (size_t)&setup));
  const uint8_t invalid[] = {0xff, 0xff, 0xff, 0xff};
  show(h, invalid, 2);
  show(h, invalid, 4);
  label[0] = 'D';
  show(h, invalid, 4);
  cs_close(&h);
}
static void query_errors(void) {
  csh h;
  assert(!cs_open(CS_ARCH_X86, CS_MODE_64, &h));
  assert(!cs_option(h, CS_OPT_DETAIL, CS_OPT_ON));
  const uint8_t bytes[] = {0x83, 0xc0, 1};
  cs_insn *i = NULL;
  assert(cs_disasm(h, bytes, sizeof bytes, 0, 1, &i) == 1);
  cs_err err = cs_option(h, CS_OPT_SYNTAX, 33);
  printf("syntax %u %u\n", err, cs_errno(h));
  size_t n = 0;
  uint64_t a = 0;
  const uint8_t *p = bytes;
  bool ok = cs_disasm_iter(h, &p, &n, &a, i);
  printf("empty %d %d\n", ok, cs_errno(h));
  for (unsigned k = 0; k < 6; k++)
    for (unsigned occ = 0; occ < 4; occ++) {
      int idx = cs_op_index(h, i, k, occ);
      printf("idx %d %d\n", idx, cs_errno(h));
    }
  cs_free(i, 1);
  cs_close(&h);
}
int main(int argc, char **argv) {
  if (argc > 1 && !strcmp(argv[1], "supported")) {
    unsigned mask = 0;
    for (unsigned a = 0; a < CS_ARCH_MAX; a++)
      if (cs_support(a))
        mask |= 1u << a;
    printf("%u\n", mask);
    return 0;
  }
  unsigned mask = argc > 1 ? (unsigned)strtoul(argv[1], NULL, 0) : ~0u;
  cs_opt_mem hooks = {hook_malloc, calloc, realloc, hook_free, vsnprintf};
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&hooks));
  across_architectures(mask);
  names_and_skip();
  query_errors();
}
