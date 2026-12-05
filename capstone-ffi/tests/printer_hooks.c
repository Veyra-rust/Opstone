// Hash the actual callback format, capacity and formatted arguments. A second
// pass changes the supplied output to verify the record consumes the hook.
#include <assert.h>
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static uint64_t digest;
static unsigned calls, rewrite;
static void mix(unsigned n) {
  digest = (digest ^ (n & 255u)) * UINT64_C(1099511628211);
}
#ifdef TRACE_ALLOCATIONS
#include "allocator_trace.h"
#endif
static int intercept(char *dst, size_t cap, const char *fmt, va_list ap) {
  for (const char *p = fmt; *p; p++)
    mix((unsigned char)*p);
  mix(0);
  for (unsigned n = 0; n < 4; n++)
    mix((unsigned)(cap >> (8 * n)));
  int ret = vsnprintf(dst, cap, fmt, ap);
  for (int i = 0; i < ret && (size_t)i + 1 < cap; i++) {
    unsigned v = (unsigned char)dst[i];
    mix(v);
    if (rewrite == 4 && v >= 'a' && v <= 'z')
      dst[i] = (char)(v - 'a' + 'A');
    if (rewrite == 4 && v >= '0' && v <= '9')
      dst[i] = (char)('0' + (v - '0' + 1) % 10);
  }
  mix(0);
  calls++;
  if (rewrite == 16) {
    // A callback may produce a different-length result. The next callback
    // must receive the capacity left by that substituted text.
    if (cap) dst[0] = cap > 1 ? '~' : '\0';
    if (cap > 1) dst[1] = '\0';
    return 1;
  }
  return ret;
}
int main(int argc, char **argv) {
#ifdef TRACE_ALLOCATIONS
  cs_opt_mem hooks = {trace_alloc, trace_zero, trace_resize, trace_release, intercept};
#else
  cs_opt_mem hooks = {malloc, calloc, realloc, free, intercept};
#endif
  if (!(argc > 1 && strcmp(argv[1], "--plain") == 0))
    assert(!cs_option(0, CS_OPT_MEM, (size_t)&hooks));
#ifndef INPUT_CAPACITY
#define INPUT_CAPACITY 32
#endif
  uint8_t req[8 + INPUT_CAPACITY];
  csh h = 0;
  cs_insn *slot = NULL;
  uint32_t last_mode = 0;
  unsigned last_arch = ~0u;
  while (fread(req, 1, sizeof(req), stdin) == sizeof(req)) {
    unsigned a = req[0], flags = req[1], len = req[2], syntax = req[3];
    uint32_t mode = (uint32_t)req[4] | (uint32_t)req[5] << 8 |
                    (uint32_t)req[6] << 16 | (uint32_t)req[7] << 24;
#ifdef TRACE_NEW_HANDLE
    last_arch = ~0u;
#endif
    if (a != last_arch || mode != last_mode) {
      if (slot)
        cs_free(slot, 1);
      if (h)
        cs_close(&h);
      assert(cs_open((cs_arch)a, (cs_mode)mode, &h) == CS_ERR_OK);
      assert(!cs_option(h, CS_OPT_DETAIL, CS_OPT_ON));
      slot = cs_malloc(h);
      assert(slot);
      slot->mnemonic[0] = 0;
      last_arch = a;
      last_mode = mode;
    }
    assert(len <= INPUT_CAPACITY);
    cs_option(h, CS_OPT_SYNTAX, syntax);
    cs_option(h, CS_OPT_UNSIGNED, flags & 2 ? CS_OPT_ON : CS_OPT_OFF);
    calls = 0;
#ifdef TRACE_ALLOCATIONS
    trace_count = trace_events = 0;
#endif
    digest = UINT64_C(14695981039346656037);
    rewrite = flags & (4 | 16);
    cs_option(h, CS_OPT_DETAIL, flags & 8 ? CS_OPT_OFF : CS_OPT_ON);
    size_t left = len;
    uint64_t pc = UINT64_C(0x1122334455667788);
    const uint8_t *p = req + 8;
    cs_insn *i = NULL;
    if (flags & 1) {
      if (cs_disasm_iter(h, &p, &left, &pc, slot))
        i = slot;
    } else if (cs_disasm(h, p, left, pc, 1, &i) == 0)
      i = NULL;
#ifdef TRACE_ALLOCATIONS
    printf("%u:%u %016" PRIx64 " ", calls, trace_events, digest);
#else
    printf("%u %016" PRIx64 " ", calls, digest);
#endif
    if (i)
      printf("%u|%u|%s|%s", i->id, i->size, i->mnemonic, i->op_str);
    putchar('\n');
    if (i && !(flags & 1))
      cs_free(i, 1);
  }
  if (slot)
    cs_free(slot, 1);
  if (h)
    cs_close(&h);
  return ferror(stdin) || ferror(stdout);
}
