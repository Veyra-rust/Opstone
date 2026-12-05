#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void emit(csh h, const cs_insn *i) {
    printf("|%u|%u|%s|%s|", i->id, i->size, i->mnemonic, i->op_str);
    for (size_t j = 0; j < i->size; j++) printf("%02x",i->bytes[j]);
    putchar('|');
    const cs_wasm *w = &i->detail->wasm;
    for (size_t j = 0; j < w->op_count; j++) {
        const cs_wasm_op *op = &w->operands[j];
        printf("%u:%u=",op->type,op->size);
        switch (op->type) {
        case WASM_OP_INT7: printf("%d",op->int7); break;
        case WASM_OP_VARUINT32: printf("%u",op->varuint32); break;
        case WASM_OP_VARUINT64: printf("%" PRIu64,op->varuint64); break;
        case WASM_OP_UINT32: printf("%u",op->uint32); break;
        case WASM_OP_UINT64: printf("%" PRIu64,op->uint64); break;
        case WASM_OP_BRTABLE:
            printf("%u,%" PRIu64 ",%u",op->brtable.length,op->brtable.address,op->brtable.default_target);
            break;
        default: abort();
        }
        putchar('/');
    }
    putchar('|');
    for (size_t j=0;j<i->detail->groups_count;j++) {
        unsigned g=i->detail->groups[j];
        printf("%u=%s,", g, cs_group_name(h,g));
    }
    putchar('|');
    for (unsigned t=WASM_OP_INT7;t<=WASM_OP_BRTABLE;t++) {
        int count=cs_op_count(h,i,t);
        printf("%d:",count);
        for(int p=1;p<=count+1;p++) printf("%d,",cs_op_index(h,i,t,p));
    }
}

static void check(csh h, cs_insn *slot, const uint8_t *data, size_t length, uint64_t pc, int iter) {
    printf("%" PRIx64 ",%zu,%d,", pc,length,iter);
    for(size_t j=0;j<length;j++) printf("%02x",data[j]);
    cs_insn *i=slot;
    const uint8_t *next=data;
    size_t left=length;
    if(iter ? cs_disasm_iter(h,&next,&left,&pc,i) : cs_disasm(h,data,length,pc,1,&i)==1) {
        printf("|accept");
        emit(h,i);
        printf("|%zu|%" PRIu64 "\n",left,pc);
        if(!iter) cs_free(i,1);
    } else puts("|reject");
}

int main(void) {
    const uint8_t patterns[][12]={
        {0},{1},{0x40},{0x7f},{0x80,0},{0xff,0xff,0xff,0xff,0xf},
        {0xff,0xff,0xff,0xff,0xff,0xff,0xff,0xff,0xff,1},
        {0x80,0x80,0x80,0x80,0x10},{2,0x80,1,2,0x81,1},
        {0x11,0x22,0x33,0x44,0x55,0x66,0x77,0x88}
    };
    csh h;
    if(cs_open(CS_ARCH_WASM,0,&h) || cs_option(h,CS_OPT_DETAIL,CS_OPT_ON)) return EXIT_FAILURE;
    cs_insn *slot=cs_malloc(h);
    if(!slot) return EXIT_FAILURE;
    for(unsigned byte=0;byte<256;byte++) {
        for(size_t p=0;p<sizeof(patterns)/sizeof(*patterns);p++) {
            uint8_t code[13]={byte};
            memcpy(code+1,patterns[p],12);
            for(size_t n=0;n<=sizeof(code);n++) {
                if(byte>=0x28 && byte<=0x3e && n>=2) {
                    // Compare complete, bounded memory immediates; native Rust
                    // regressions handle missing or malformed offset operands.
                    size_t pos=1;
                    for(int operand=0;operand<2;operand++) {
                        size_t k=0;
                        while(k<5 && pos<n && (code[pos++] & 0x80)) k++;
                        if(k>=5 || pos>n || (code[pos-1]&0x80)) {pos=n+1;break;}
                        if(operand==0 && pos==n) {pos=n+1;break;}
                    }
                    if(pos>n) continue;
                }
                for(int iter=0;iter<=1;iter++) check(h,slot,code,n,p%2 ? UINT64_MAX-3 : 0x100001000ULL,iter);
            }
        }
    }
    // Table large enough to exercise truncation of the public byte array.
    uint8_t table[33]={0x0e,30};
    for(size_t i=2;i<sizeof(table);i++) table[i]=(uint8_t)i;
    for(int iter=0;iter<=1;iter++) check(h,slot,table,sizeof(table),UINT64_MAX-1,iter);
    cs_free(slot,1);
    cs_close(&h);
}
