/* Public memory callback ownership and failure tests for the stable C interface. */
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <stdarg.h>
#include <string.h>
#include <capstone/capstone.h>

static void *live[4096];
static size_t count;
static int fail;
static int fail_resize;
static size_t resize_count, resized[8];
static unsigned formatted;
static int check_format;
static int print_hook(char *out, size_t capacity, const char *fmt, va_list args) {
    if (check_format && (!strcmp(fmt,"0x%02x") || !strcmp(fmt,", 0x%02x"))) {
        int byte=va_arg(args,int);
        ++formatted;
        return snprintf(out,capacity,fmt[0]==',' ? "/%02X" : "@%02X",(unsigned)byte);
    }
    return vsnprintf(out,capacity,fmt,args);
}
static size_t skip_three(const uint8_t *p,size_t size,size_t offset,void *user) {
    (void)p;(void)user;
    return size-offset >= 3 ? 3 : 0;
}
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
    if (resize_count<sizeof(resized)/sizeof(*resized)) resized[resize_count]=n;
    ++resize_count;
    if (fail || (fail_resize && resize_count==(size_t)fail_resize)) return NULL;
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
static void bulk_growth(csh h) {
    uint8_t code[40*4];
    const uint8_t nop[]={0x1f,0x20,0x03,0xd5};
    for (size_t i=0;i<40;++i) memcpy(code+i*4,nop,4);
    size_t initial=count;
    for (int stage=1;stage<=2;++stage) {
        cs_insn *block=NULL;
        resize_count=0;
        fail_resize=stage;
        assert(cs_disasm(h,code,sizeof(code),0,0,&block)==0);
        assert(block==NULL && cs_errno(h)==CS_ERR_MEM && count==initial);
    }
    fail_resize=0;
    resize_count=0;
    cs_insn *block=NULL;
    assert(cs_disasm(h,code,sizeof(code),0,0,&block)==40);
    assert(resize_count==2 && resized[0]==83*sizeof(*block) && resized[1]==40*sizeof(*block));
    for(size_t n=0;n<40;n++) {
        assert(block[n].address==4*n && block[n].id==ARM64_INS_NOP && find(block[n].detail)<count);
    }
    cs_free(block,40);
    assert(count==initial);
}
static void skip_format(void) {
    csh h=0;
    assert(cs_open(CS_ARCH_X86,CS_MODE_64,&h)==CS_ERR_OK);
    cs_opt_skipdata skip={"db",skip_three,NULL};
    assert(cs_option(h,CS_OPT_SKIPDATA_SETUP,(size_t)&skip)==CS_ERR_OK);
    assert(cs_option(h,CS_OPT_SKIPDATA,CS_OPT_ON)==CS_ERR_OK);
    const uint8_t data[]={0xff,0xff,0xfe};
    cs_insn *insn=NULL;
    check_format=1;formatted=0;
    assert(cs_disasm(h,data,sizeof(data),0,1,&insn)==1);
    assert(formatted==3 && !strcmp(insn[0].op_str,"@FF/FF/FE"));
    cs_free(insn,1);
    insn=cs_malloc(h);
    const uint8_t *p=data;
    size_t n=sizeof(data);
    uint64_t address=0;
    assert(cs_disasm_iter(h,&p,&n,&address,insn) && !strcmp(insn->op_str,"@FF/FF/FE"));
    assert(formatted==6 && n==0 && address==3);
    cs_free(insn,1);
    check_format=0;
    cs_close(&h);
}
int main(void) {
    cs_opt_mem invalid={0}, hooks={m,c,r,f,print_hook};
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
    bulk_growth(h);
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
    skip_format();assert(count==0);
    puts("Custom allocator ownership, bulk growth/shrink failures, iterator reuse and skip-data formatting passed");
}
