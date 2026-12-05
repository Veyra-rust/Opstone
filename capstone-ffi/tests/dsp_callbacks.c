// Compare real variadic arguments, destination capacities, and publicly
// rendered text.
#include <assert.h>
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static unsigned calls, mutate;
static void escaped(const char *s) {
  for (; *s; ++s) {
    if (*s == '\n' || *s == '\r')
      printf("\\x%02x", (unsigned char)*s);
    else
      putchar((unsigned char)*s);
  }
}
static int format(char *dst, size_t left, const char *fmt, va_list ap) {
  char observation[768];
  va_list cp;
  va_copy(cp, ap);
  int needed = vsnprintf(observation, sizeof observation, fmt, cp);
  va_end(cp);
  assert(needed >= 0 && (size_t)needed < sizeof observation);
  printf("|%zu:", left);
  escaped(fmt);
  fputs("=>", stdout);
  escaped(observation);
  calls++;
  if (mutate == 2 && fmt[0] == '#')
    return snprintf(dst, left, "!%s", observation);
  if (mutate && !strcmp(fmt, "b%s"))
    return snprintf(dst, left, "ble+");
  if (mutate &&
      (!strcmp(fmt, "%%%s") || !strcmp(fmt, "%u") || !strcmp(fmt, ".D%s%u") ||
       !strcmp(fmt, "#%f") || !strcmp(fmt, "#0x%x") || !strcmp(fmt, "%s:%s")))
    return snprintf(dst, left, "<%s>", observation);
  return vsnprintf(dst, left, fmt, ap);
}
static void run(csh h, unsigned mode, const uint8_t *data, size_t n,
                uint64_t pc) {
  cs_insn *slot = cs_malloc(h);
  assert(slot);
  // The stable handmade PPC aliases examine the preceding slot mnemonic.
  // cs_malloc initializes its detail pointer but leaves mnemonic uninitialized.
  slot->mnemonic[0] = '\0';
  calls = 0;
  const uint8_t *next = data;
  while (cs_disasm_iter(h, &next, &n, &pc, slot)) {
    printf("=>%u@", slot->id);
    escaped(slot->mnemonic);
    putchar('/');
    escaped(slot->op_str);
    if (mode == 8 && slot->detail)
      printf("(%d,%d,%d)", slot->detail->arm.writeback,
             slot->detail->arm.post_index, slot->detail->writeback);
    if (mode % 3 == 2 && mode < 3)
      printf("(%u,%u,%d)", slot->detail->ppc.bc, slot->detail->ppc.bh,
             slot->detail->ppc.update_cr0);
  }
  printf("#%u,%zu\n", calls, n);
  cs_free(slot, 1);
}
int main(int argc, char **argv) {
  cs_opt_mem hook = {malloc, calloc, realloc, free, format};
  assert(cs_option(0, CS_OPT_MEM, (size_t)&hook) == CS_ERR_OK);
  csh h[6];
  for (int m = 0; m < 6; m++) {
    cs_arch a = m % 3 == 0   ? CS_ARCH_SYSZ
                : m % 3 == 1 ? CS_ARCH_TMS320C64X
                             : CS_ARCH_PPC;
    cs_mode mode =
        a == CS_ARCH_PPC ? CS_MODE_64 | CS_MODE_BIG_ENDIAN : CS_MODE_BIG_ENDIAN;
    assert(!cs_open(a, mode, &h[m]));
    assert(!cs_option(h[m], CS_OPT_DETAIL, m < 3 ? CS_OPT_ON : CS_OPT_OFF));
  }
  if (argc > 1 && !strcmp(argv[1], "batch")) {
    uint8_t x[36];
    while (fread(x, 1, sizeof x, stdin) == sizeof x) {
      if (x[0] >= 6 || x[2] > 32)
        return EXIT_FAILURE;
      if (x[0] % 3 == 2) {
        cs_option(h[x[0]], CS_OPT_MODE,
                  CS_MODE_BIG_ENDIAN | (x[3] & 2   ? CS_MODE_QPX
                                        : x[3] & 4 ? CS_MODE_PS
                                                   : CS_MODE_64));
        cs_option(h[x[0]], CS_OPT_SYNTAX,
                  x[3] & 1 ? CS_OPT_SYNTAX_NOREGNAME : CS_OPT_SYNTAX_DEFAULT);
      }
      mutate = x[1];
      run(h[x[0]], x[0], x + 4, x[2], 0x1000);
    }
  } else {
    const uint8_t sysz[] = {0xed, 0,    0,    0,    0, 0x1a, 0x5a, 0x0f, 0x1f,
                            0xff, 0xc2, 0x09, 0x80, 0, 0,    0,    7,    0xf7};
    const uint8_t dsp[] = {1,    0xac, 0x88, 0x40, 0x81, 0xac, 0x88,
                           0x43, 0,    0,    0,    0,    2,    0x90,
                           0x32, 0x96, 2,    0x80, 0x46, 0x9e, 5,
                           0x3c, 0x83, 0xe6, 0xb,  0xc,  0x8b, 0x24};
    const uint8_t ppc[] = {0x80, 0x20, 0,    0,    0x80, 0x3f, 0, 0,
                           0x10, 0x43, 0x23, 0xe,  0xd0, 0x44, 0, 0x80,
                           0x4c, 0x43, 0x22, 2,    0x2d, 3,    0, 0x80,
                           0x7c, 0x43, 0x20, 0x14, 0x4f, 0x20, 0, 0x21};
    for (mutate = 0; mutate < 2; mutate++)
      for (int i = 0; i < 6; i++) {
        run(h[i], i,
            i % 3 == 0   ? sysz
            : i % 3 == 1 ? dsp
                         : ppc,
            i % 3 == 0   ? sizeof sysz
            : i % 3 == 1 ? sizeof dsp
                         : sizeof ppc,
            0x1000);
      }
    csh m68k, tricore;
    assert(!cs_open(CS_ARCH_M68K, CS_MODE_M68K_040, &m68k));
    assert(!cs_open(CS_ARCH_TRICORE, CS_MODE_TRICORE_162, &tricore));
    const uint8_t fp[] = {0xf2, 0x3c, 0x44, 0x00, 0x3f, 0xc0, 0x00,
                          0x00, 0x0c, 0xfc, 0x00, 0x00, 0x00, 0x00};
    const uint8_t tc[] = {0x09, 0xff, 0x08, 0x29, 0x7e,
                          0xaa, 0x8f, 0xff, 0x83, 0x81};
    for (unsigned d = 0; d < 2; ++d) {
      assert(!cs_option(m68k, CS_OPT_DETAIL, d ? CS_OPT_ON : CS_OPT_OFF));
      assert(!cs_option(tricore, CS_OPT_DETAIL, d ? CS_OPT_ON : CS_OPT_OFF));
      for (mutate = 0; mutate < 2; ++mutate) {
        run(m68k, 6, fp, sizeof(fp), 0x1000);
        run(tricore, 7, tc, sizeof(tc), 0x1000);
      }
    }
    cs_close(&m68k);
    cs_close(&tricore);
    csh a32, thumb;
    assert(!cs_open(CS_ARCH_ARM, CS_MODE_ARM, &a32));
    assert(!cs_open(CS_ARCH_ARM, CS_MODE_THUMB, &thumb));
    const uint8_t arm_in[] = {1,    0,    0x80, 0xe2, 0x10, 0x0c,
                              0xc2, 0xf2, 0,    0x0a, 0xb0, 0xee};
    const uint8_t thumb_in[] = {0xdf, 0xf8, 0x08, 0x70, 0x03,
                                0x20, 0xd0, 0xe8, 0x10, 0xf0};
    for (unsigned d = 0; d < 2; ++d) {
      assert(!cs_option(a32, CS_OPT_DETAIL, d ? CS_OPT_ON : CS_OPT_OFF));
      assert(!cs_option(thumb, CS_OPT_DETAIL, d ? CS_OPT_ON : CS_OPT_OFF));
      for (mutate = 0; mutate < 3; ++mutate) {
        run(a32, 8, arm_in, sizeof arm_in, 0x1000);
        run(thumb, 8, thumb_in, sizeof thumb_in, 0x1000);
      }
    }
    cs_close(&a32);
    cs_close(&thumb);
  }
  for (int m = 0; m < 6; m++)
    cs_close(&h[m]);
  return 0;
}
