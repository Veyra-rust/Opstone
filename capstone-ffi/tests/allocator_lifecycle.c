/* Trace the 5.0.9 allocator calls using only the public header. The pointer
 * numbers are allocation IDs for this handle and do not depend on the host. */
#include <assert.h>
#include <capstone/capstone.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void *live[128];
static unsigned calls, reject, issued, reject_resize;
static const csh *closing;
static unsigned id(const void *p) {
  if (!p)
    return 0;
  for (unsigned i = 1; i <= issued; ++i)
    if (live[i] == p)
      return i;
  abort();
}
static void *save(void *p) {
  assert(issued + 1 < sizeof(live) / sizeof(*live));
  if (p)
    live[++issued] = p;
  return p;
}
static void *allocate(size_t n) {
  printf(" M%zu", n);
  return ++calls == reject ? NULL : save(malloc(n));
}
static void *zero(size_t n, size_t s) {
  printf(" C%zu*%zu", n, s);
  return ++calls == reject ? NULL : save(calloc(n, s));
}
static void *resize(void *p, size_t n) {
  unsigned old = id(p);
  printf(" R%u:%zu", old, n);
  if (++calls == reject || reject_resize)
    return NULL;
  void *q = realloc(p, n);
  if (q) {
    if (old)
      live[old] = q;
    else
      save(q);
  }
  return q;
}
static void release(void *p) {
  unsigned i = id(p);
  printf(" F%u", i);
  if (closing)
    printf("/live=%u", *closing != 0);
  live[i] = NULL;
  free(p);
}
/* Both hook tables use the same C allocator. Prefixes identify the table
 * consulted for each operation after replacement. */
static void *allocate_b(size_t n) {
  printf(" B");
  return allocate(n);
}
static void *zero_b(size_t n, size_t s) {
  printf(" B");
  return zero(n, s);
}
static void *resize_b(void *p, size_t n) {
  printf(" B");
  return resize(p, n);
}
static void release_b(void *p) {
  printf(" B");
  release(p);
}
static const cs_opt_mem first = {allocate, zero, resize, release, vsnprintf};
static int switch_during_print;
static unsigned b_fragments;
static csh rename_handle;
static const cs_opt_mnem *pending_rename;
static int format_b(char *dst, size_t n, const char *fmt, va_list ap) {
  ++b_fragments;
  printf(" BP");
  if (pending_rename) {
    const cs_opt_mnem *opt = pending_rename;
    pending_rename = NULL;
    assert(!cs_option(rename_handle, CS_OPT_MNEMONIC, (size_t)opt));
  }
  if (switch_during_print) {
    switch_during_print = 0;
    assert(!cs_option(0, CS_OPT_MEM, (size_t)&first));
  }
  return vsnprintf(dst, n, fmt, ap);
}
static const cs_opt_mem second = {allocate_b, zero_b, resize_b, release_b,
                                  format_b};
static unsigned supported(void) {
  unsigned mask = 0;
  for (int a = 0; a < CS_ARCH_MAX; ++a)
    if (cs_support(a))
      mask |= 1u << a;
  return mask;
}
struct sample {
  unsigned mode, len;
  uint8_t bytes[8];
};
static const struct sample samples[CS_ARCH_MAX] = {
    {0, 4, {3, 16, 130, 224}},
    {0, 4, {130, 0, 37, 139}},
    {CS_MODE_MIPS32, 4, {8, 0, 224, 3}},
    {CS_MODE_64, 1, {0x90}},
    {CS_MODE_BIG_ENDIAN, 4, {124, 2, 31, 172}},
    {CS_MODE_BIG_ENDIAN, 4, {128, 0, 0, 0}},
    {0, 6, {236, 0, 128, 0, 0, 217}},
    {0, 2, {254, 15}},
    {0, 2, {0x4e, 0x71}},
    {CS_MODE_BIG_ENDIAN, 4, {1, 172, 136, 64}},
    {CS_MODE_M680X_6800, 1, {1}},
    {0, 1, {0}},
    {0, 1, {0xea}},
    {0, 1, {1}},
    {0, 8, {0, 0, 0, 0, 1, 0, 0, 0}},
    {CS_MODE_RISCV32, 4, {55, 52, 0, 0}},
    {CS_MODE_SH2, 2, {9, 0}},
    {CS_MODE_TRICORE_162, 4, {109, 0, 67, 4}},
};
static void stream(unsigned arch, int detail) {
  const struct sample *s = &samples[arch];
  csh h = 0;
  calls = issued = reject = 0;
  printf("stream=%u detail=%d", arch, detail);
  assert(!cs_open((cs_arch)arch, (cs_mode)s->mode, &h));
  assert(!cs_option(h, CS_OPT_DETAIL, detail ? CS_OPT_ON : CS_OPT_OFF));
  cs_insn *slot = cs_malloc(h);
  assert(slot);
  for (unsigned pass = 0; pass < 2; ++pass) {
    const uint8_t *p = s->bytes;
    size_t n = s->len;
    uint64_t pc = 0;
    printf(" iter");
    int ok = cs_disasm_iter(h, &p, &n, &pc, slot);
    printf("=%d", ok);
  }
  cs_free(slot, 1);
  cs_insn *rows = NULL;
  size_t n = cs_disasm(h, s->bytes, s->len, 0, 1, &rows);
  printf(" bulk=%zu", n);
  cs_free(rows, n);
  cs_close(&h);
  putchar('\n');
}
static void first_array(unsigned arch) {
  const struct sample *s = &samples[arch];
  csh h = 0;
  calls = issued = reject = 0;
  printf("array=%u", arch);
  assert(!cs_open((cs_arch)arch, (cs_mode)s->mode, &h));
  reject = calls + 1;
  cs_insn *rows = (cs_insn *)(uintptr_t)77;
  size_t n = cs_disasm(h, s->bytes, s->len, 0, 1, &rows);
  printf(" count=%zu errno=%u unchanged=%u", n, cs_errno(h),
         rows == (void *)(uintptr_t)77);
  cs_close(&h);
  putchar('\n');
}
static void bpf_failure(void) {
  const struct sample *s = &samples[CS_ARCH_BPF];
  csh h = 0;
  calls = issued = reject = 0;
  printf("BPF temporary");
  assert(!cs_open(CS_ARCH_BPF, 0, &h));
  cs_insn *slot = cs_malloc(h);
  const uint8_t *p = s->bytes;
  size_t len = s->len;
  uint64_t pc = 0;
  reject = calls + 1;
  int ok = cs_disasm_iter(h, &p, &len, &pc, slot);
  printf(" failed=%d/%zu/%u", ok, len, cs_errno(h));
  ok = cs_disasm_iter(h, &p, &len, &pc, slot);
  printf(" retry=%d/%zu/%u", ok, len, cs_errno(h));
  cs_free(slot, 1);
  cs_close(&h);
  putchar('\n');
}
static void mnemonic_nodes(unsigned arch) {
  csh h = 0;
  calls = issued = reject = 0;
  printf("mnemonic nodes");
  assert(!cs_open((cs_arch)arch, (cs_mode)samples[arch].mode, &h));
  const cs_opt_mnem names[] = {{4, "first"},   {9, "second"}, {12, "third"},
                               {4, "changed"}, {9, NULL},     {21, "last"}};
  for (size_t i = 0; i < sizeof(names) / sizeof(*names); ++i)
    assert(!cs_option(h, CS_OPT_MNEMONIC, (size_t)&names[i]));
  closing = &h;
  assert(!cs_close(&h));
  closing = NULL;
  assert(!h);
  putchar('\n');
}

static void switch_hooks(unsigned arch, int during_print) {
  csh h = 0;
  calls = issued = reject = 0;
  printf("switch=%u/%d", arch, during_print);
  /* ADD with shifted immediate calls the formatter three times. */
  static const struct sample shifted = {0, 4, {0xad, 0xfc, 0x7f, 0x11}};
  const struct sample *s = during_print ? &shifted : &samples[arch];
  assert(!cs_open((cs_arch)arch, (cs_mode)s->mode, &h));
  cs_insn *old = cs_malloc(h);
  assert(old);
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&second));
  const uint8_t *p = s->bytes;
  size_t size = s->len;
  uint64_t pc = 0;
  b_fragments = 0;
  switch_during_print = during_print;
  assert(cs_disasm_iter(h, &p, &size, &pc, old));
  assert(!switch_during_print);
  if (during_print)
    assert(b_fragments == 1);
  printf(" iter=%s", old->mnemonic);
  cs_free(old, 1);
  uint8_t code[40 * 8];
  for (unsigned i = 0; i < 40; ++i)
    memcpy(code + i * s->len, s->bytes, s->len);
  cs_insn *rows = NULL;
  size_t n = cs_disasm(h, code, 40 * s->len, 0, 0, &rows);
  assert(n == 40);
  assert(!cs_option(h, CS_OPT_MEM, (size_t)&first));
  cs_free(rows, n);
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&second));
  closing = &h;
  assert(!cs_close(&h));
  closing = NULL;
  assert(!h);
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&first));
  putchar('\n');
}
static void rename_during_print(int bulk) {
  csh h = 0;
  calls = issued = reject = 0;
  printf("rename during print=%d", bulk);
  const uint8_t code[] = {0xad, 0xfc, 0x7f, 0x11};
  const cs_opt_mnem names[] = {{ARM64_INS_ADD, "hooked"},
                               {ARM64_INS_ADD, "replacement"},
                               {ARM64_INS_ADD, NULL}};
  assert(!cs_open(CS_ARCH_ARM64, 0, &h));
  rename_handle = h;
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&second));
  for (unsigned i = 0; i < 3; ++i) {
    cs_insn *row;
    pending_rename = &names[i];
    if (bulk) {
      assert(cs_disasm(h, code, sizeof(code), 0, 1, &row) == 1);
    } else {
      row = cs_malloc(h);
      const uint8_t *p = code;
      size_t size = sizeof(code);
      uint64_t pc = 0;
      assert(cs_disasm_iter(h, &p, &size, &pc, row));
    }
    assert(!pending_rename);
    printf(" mnemonic=%s", row->mnemonic);
    cs_free(row, 1);
  }
  cs_close(&h);
  rename_handle = 0;
  assert(!cs_option(0, CS_OPT_MEM, (size_t)&first));
  putchar('\n');
}
static void failed_resize(unsigned words, int detail, int skip) {
  const struct sample *s = &samples[CS_ARCH_ARM64];
  csh h = 0;
  calls = issued = reject = 0;
  printf("failed resize=%u/%d/%d", words, detail, skip);
  assert(!cs_open(CS_ARCH_ARM64, 0, &h));
  assert(!cs_option(h, CS_OPT_DETAIL, detail ? CS_OPT_ON : CS_OPT_OFF));
  assert(!cs_option(h, CS_OPT_SKIPDATA, skip ? CS_OPT_ON : CS_OPT_OFF));
  uint8_t code[33 * 4];
  assert(words <= 33);
  for (unsigned i = 0; i < words; ++i)
    memcpy(code + 4 * i, s->bytes, 4);
  if (skip)
    memset(code, 255, 4);
  reject_resize = 1;
  cs_insn *rows = (cs_insn *)(uintptr_t)77;
  size_t n = cs_disasm(h, code, words * 4, 0, 0, &rows);
  printf(" count=%zu null=%u errno=%u", n, rows == NULL, cs_errno(h));
  assert(!n && rows == NULL && cs_errno(h) == CS_ERR_MEM);
  reject_resize = 0;
  n = cs_disasm(h, s->bytes, 4, 0, 1, &rows);
  assert(n == 1 && cs_errno(h) == CS_ERR_OK);
  cs_free(rows, n);
  cs_close(&h);
  for (unsigned i = 1; i <= issued; ++i)
    assert(!live[i]);
  putchar('\n');
}
static void probe(unsigned arch, unsigned mode, unsigned fail) {
  csh h = 77;
  calls = issued = 0;
  reject = fail;
  printf("arch=%u mode=%08x fail=%u", arch, mode, fail);
  cs_err err = cs_open((cs_arch)arch, (cs_mode)mode, &h);
  printf(" => %u %u", err, h == 77 ? 77 : id((const void *)h));
  if (err == CS_ERR_OK) {
    err = cs_close(&h);
    printf(" close=%u/%u", err, (unsigned)h);
  }
  for (unsigned i = 1; i <= issued; ++i)
    assert(live[i] == NULL);
  putchar('\n');
}
int main(int argc, char **argv) {
  if (argc > 1 && !strcmp(argv[1], "supported")) {
    printf("%u\n", supported());
    return 0;
  }
  unsigned mask = argc > 1 ? (unsigned)strtoul(argv[1], NULL, 0) : supported();
  assert(cs_option(0, CS_OPT_MEM, (size_t)&first) == CS_ERR_OK);
  for (unsigned a = 0; a < CS_ARCH_MAX; ++a)
    if (mask & (1u << a)) {
      unsigned mode = a == CS_ARCH_M680X ? CS_MODE_M680X_6800 : 0;
      if (a == CS_ARCH_X86)
        mode = CS_MODE_64;
      if (a == CS_ARCH_SH)
        mode = CS_MODE_SH2;
      probe(a, mode, 0);
      probe(a, mode, 1);
      if (a == CS_ARCH_M68K || a == CS_ARCH_M680X || a == CS_ARCH_SH)
        probe(a, mode, 2);
      stream(a, 0);
      stream(a, 1);
      first_array(a);
      if (a == CS_ARCH_M680X)
        probe(a, 0, 0);
      if (a == CS_ARCH_EVM || a == CS_ARCH_WASM)
        probe(a, 1, 0);
      if (a == CS_ARCH_BPF)
        bpf_failure();
    }
  if (mask & (1u << CS_ARCH_ARM64)) {
    for (unsigned i = 0; i < 2; ++i)
      for (int detail = 0; detail <= 1; ++detail)
        for (int skip = 0; skip <= 1; ++skip)
          failed_resize(i ? 33 : 3, detail, skip);
    mnemonic_nodes(CS_ARCH_ARM64);
    rename_during_print(0);
    rename_during_print(1);
    switch_hooks(CS_ARCH_ARM64, 0);
    switch_hooks(CS_ARCH_ARM64, 1);
  }
  if (mask & (1u << CS_ARCH_X86))
    switch_hooks(CS_ARCH_X86, 0);
  return 0;
}
