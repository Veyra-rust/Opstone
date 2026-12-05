/* The client inspects actual 5.0.9 printf formats, arguments and callback capacity. */
#include <assert.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <inttypes.h>
#include <capstone/capstone.h>

static unsigned calls;
static int format(char *dst,size_t n,const char *fmt,va_list args) {
    ++calls;
    printf("format [%s] available %zu\n",fmt,n);
    if (!strcmp(fmt,"%02x")) {
        return snprintf(dst,n,"<%02X>",(unsigned)va_arg(args,int));
    }
    if (!strcmp(fmt,"i32.const")) return snprintf(dst,n,"c32");
    if (!strcmp(fmt,"\t0x%lx")) return snprintf(dst,n,"\tcustom(%lx)",va_arg(args,unsigned long));
    return vsnprintf(dst,n,fmt,args);
}

static void show(csh handle,const uint8_t *data,size_t size) {
    cs_insn *slot=cs_malloc(handle);
    const uint8_t *cur=data;
    uint64_t addr=0x100001234ull;
    assert(slot);
    while(size) {
        size_t before=size;
        assert(cs_disasm_iter(handle,&cur,&size,&addr,slot));
        assert(before>size && slot->detail);
        printf("%s [%s]\n",slot->mnemonic,slot->op_str);
        if(!strcmp(slot->mnemonic,"i64.const")) {
            assert(slot->detail->wasm.operands[0].varuint64==UINT64_C(0x100000001));
        }
    }
    cs_free(slot,1);
}
int main(void) {
    cs_opt_mem hooks={malloc,calloc,realloc,free,format};
    assert(cs_option(0,CS_OPT_MEM,(size_t)&hooks)==CS_ERR_OK);
    csh evm, wasm;
    assert(cs_open(CS_ARCH_EVM,0,&evm)==CS_ERR_OK && cs_open(CS_ARCH_WASM,0,&wasm)==CS_ERR_OK);
    assert(cs_option(evm,CS_OPT_DETAIL,CS_OPT_ON)==CS_ERR_OK && cs_option(wasm,CS_OPT_DETAIL,CS_OPT_ON)==CS_ERR_OK);
    const uint8_t evm_code[]={0x61,0xfe,0x02,0x00};
    show(evm,evm_code,sizeof(evm_code));
    assert(calls==2);
    const uint8_t wasm_code[]={
        0x01,0x41,0xe5,0x8e,0x26,0x42,0x81,0x80,0x80,0x80,0x10,
        0x43,0x23,0x01,0x00,0x00,0x44,0xab,0x89,0x67,0x45,0x23,0x01,0,0,
        0x28,0x02,0x04,0x02,0x40,0x0e,0x02,0x01,0x02,0x03};
    show(wasm,wasm_code,sizeof(wasm_code));
    assert(calls>18);
    cs_close(&evm);cs_close(&wasm);
    return 0;
}
