/* Public memory callback ownership and failure tests for the stable C interface. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <capstone/capstone.h>

static void *live[4096];
static size_t count;
static int fail;
static void *record(void *p) {
    if (!p) return NULL;
    assert(count<sizeof(live)/sizeof(*live));
    live[count++]=p;
    return p;
}
static size_t find(const void *p) {
    for (size_t n=0;n<count;n++) if (live[n]==p) return n;
    return count;
}
static void *m(size_t n) {return fail ? NULL : record(malloc(n));}
static void *c(size_t n,size_t s) {return fail ? NULL : record(calloc(n,s));}
static void *r(void *p,size_t n) {
    if (!p) return m(n);
    size_t k=find(p);
    assert(k<count);
    if (fail) return NULL;
    void *result=realloc(p,n);
    if (result) live[k]=result;
    return result;
}
static void f(void *p) {
    if (!p) return;
    size_t k=find(p);
    assert(k<count);
    live[k]=live[--count];
    free(p);
}
int main(void) {
    cs_opt_mem invalid={0}, hooks={m,c,r,f,vsnprintf};
    csh h=0;
    assert(cs_option(0,CS_OPT_MEM,(size_t)&invalid)==CS_ERR_OK);
    assert(cs_open(CS_ARCH_ARM64,0,&h)==CS_ERR_MEMSETUP);
    assert(cs_option(0,CS_OPT_MEM,(size_t)&hooks)==CS_ERR_OK);
    fail=1;assert(cs_open(CS_ARCH_ARM64,0,&h)==CS_ERR_MEM);
    fail=0;assert(cs_open(CS_ARCH_ARM64,0,&h)==CS_ERR_OK);
    assert(count!=0 && cs_option(h,CS_OPT_DETAIL,CS_OPT_ON)==CS_ERR_OK);
    const uint8_t bytes[]={0xe0,0x03,0x00,0xaa,0xc0,0x03,0x5f,0xd6};
    cs_insn *block=NULL;
    assert(cs_disasm(h,bytes,sizeof(bytes),0,0,&block)==2);
    assert(find(block)<count && find(block[0].detail)<count && find(block[1].detail)<count);
    cs_free(block,2);
    cs_insn *slot=cs_malloc(h);
    assert(slot && find(slot)<count && find(slot->detail)<count);
    const uint8_t *cursor=bytes;
    size_t remaining=sizeof(bytes);
    uint64_t pc=0;
    cs_detail *original=slot->detail;
    assert(cs_disasm_iter(h,&cursor,&remaining,&pc,slot) && slot->detail==original);
    assert(cs_disasm_iter(h,&cursor,&remaining,&pc,slot) && slot->detail==original);
    cs_free(slot,1);
    fail=1;assert(cs_malloc(h)==NULL && cs_errno(h)==CS_ERR_MEM);
    fail=0;assert(cs_close(&h)==CS_ERR_OK && count==0);
    puts("Custom allocator ownership, zero-initialization setup, failure propagation and iterator reuse passed");
}
