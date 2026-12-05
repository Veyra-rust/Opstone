/* Trace the 5.0.9 allocator calls using only the public header. The pointer
 * numbers are allocation IDs for this handle and do not depend on the host. */
#include <assert.h>
#include <capstone/capstone.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void *live[32];
static unsigned calls, reject, issued;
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
  if (++calls == reject)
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
  live[i] = NULL;
  free(p);
}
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
  const cs_opt_mem mem = {allocate, zero, resize, release, vsnprintf};
  assert(cs_option(0, CS_OPT_MEM, (size_t)&mem) == CS_ERR_OK);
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
  return 0;
}
