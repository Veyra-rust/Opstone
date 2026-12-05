// Compare individual promoted arguments as well as their formatted result.
// The common client exercises both disassembly entry points and text
// substitution.
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int arm64_vsnprintf(char *, size_t, const char *, va_list);
#ifdef vsnprintf
#undef vsnprintf
#endif
#define vsnprintf arm64_vsnprintf
#include "printer_hooks.c"
#undef vsnprintf

static void mix_word(uint64_t value) {
  for (unsigned i = 0; i < 8; ++i)
    mix((unsigned)(value >> (i * 8)));
}

static int arm64_vsnprintf(char *dst, size_t capacity, const char *format,
                           va_list args) {
  va_list values;
  va_copy(values, args);
  for (const char *p = format; *p; ++p) {
    if (*p != '%')
      continue;
    ++p;
    if (*p == '%')
      continue;
    while (*p && strchr("#0- +.123456789", *p))
      ++p;
    unsigned length = 0;
    while (*p == 'l') {
      ++length;
      ++p;
    }
    switch (*p) {
    case 's': {
      const char *s = va_arg(values, const char *);
      size_t n = strlen(s);
      mix_word(n);
      for (size_t i = 0; i < n; ++i)
        mix((unsigned char)s[i]);
      break;
    }
    case 'c':
      mix_word((uint64_t)va_arg(values, int));
      break;
    case 'f': {
      double value = va_arg(values, double);
      uint64_t bits;
      memcpy(&bits, &value, sizeof bits);
      mix_word(bits);
      break;
    }
    case 'x':
    case 'u':
      if (length == 2)
        mix_word(va_arg(values, unsigned long long));
      else if (length == 1)
        mix_word(va_arg(values, unsigned long));
      else
        mix_word(va_arg(values, unsigned));
      break;
    default:
      fprintf(stderr, "Unexpected ARM64 format: %s\n", format);
      abort();
    }
  }
  va_end(values);
  return vsnprintf(dst, capacity, format, args);
}
