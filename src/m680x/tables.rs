// Generated from Capstone 5.0.9 by tools/stable/gen_m680x.py. See NOTICE.
impl Register {
    pub const INVALID: Self = Self(0);
    pub const A: Self = Self(1);
    pub const B: Self = Self(2);
    pub const E: Self = Self(3);
    pub const F: Self = Self(4);
    pub const ZERO: Self = Self(5);
    pub const D: Self = Self(6);
    pub const W: Self = Self(7);
    pub const CC: Self = Self(8);
    pub const DP: Self = Self(9);
    pub const MD: Self = Self(10);
    pub const HX: Self = Self(11);
    pub const H: Self = Self(12);
    pub const X: Self = Self(13);
    pub const Y: Self = Self(14);
    pub const S: Self = Self(15);
    pub const U: Self = Self(16);
    pub const V: Self = Self(17);
    pub const Q: Self = Self(18);
    pub const PC: Self = Self(19);
    pub const TMP2: Self = Self(20);
    pub const TMP3: Self = Self(21);
    pub fn name(self) -> Option<&'static str> {
        const NAMES:&[&str] = &["<invalid>","a","b","e","f","0","d","w","cc","dp","md","hx","h","x","y","s","u","v","q","pc","tmp2","tmp3"];
        NAMES.get(self.0 as usize).copied()
    }
}
impl InstructionId {
    pub const INVLD: Self = Self(0);
    pub const ABA: Self = Self(1);
    pub const ABX: Self = Self(2);
    pub const ABY: Self = Self(3);
    pub const ADC: Self = Self(4);
    pub const ADCA: Self = Self(5);
    pub const ADCB: Self = Self(6);
    pub const ADCD: Self = Self(7);
    pub const ADCR: Self = Self(8);
    pub const ADD: Self = Self(9);
    pub const ADDA: Self = Self(10);
    pub const ADDB: Self = Self(11);
    pub const ADDD: Self = Self(12);
    pub const ADDE: Self = Self(13);
    pub const ADDF: Self = Self(14);
    pub const ADDR: Self = Self(15);
    pub const ADDW: Self = Self(16);
    pub const AIM: Self = Self(17);
    pub const AIS: Self = Self(18);
    pub const AIX: Self = Self(19);
    pub const AND: Self = Self(20);
    pub const ANDA: Self = Self(21);
    pub const ANDB: Self = Self(22);
    pub const ANDCC: Self = Self(23);
    pub const ANDD: Self = Self(24);
    pub const ANDR: Self = Self(25);
    pub const ASL: Self = Self(26);
    pub const ASLA: Self = Self(27);
    pub const ASLB: Self = Self(28);
    pub const ASLD: Self = Self(29);
    pub const ASR: Self = Self(30);
    pub const ASRA: Self = Self(31);
    pub const ASRB: Self = Self(32);
    pub const ASRD: Self = Self(33);
    pub const ASRX: Self = Self(34);
    pub const BAND: Self = Self(35);
    pub const BCC: Self = Self(36);
    pub const BCLR: Self = Self(37);
    pub const BCS: Self = Self(38);
    pub const BEOR: Self = Self(39);
    pub const BEQ: Self = Self(40);
    pub const BGE: Self = Self(41);
    pub const BGND: Self = Self(42);
    pub const BGT: Self = Self(43);
    pub const BHCC: Self = Self(44);
    pub const BHCS: Self = Self(45);
    pub const BHI: Self = Self(46);
    pub const BIAND: Self = Self(47);
    pub const BIEOR: Self = Self(48);
    pub const BIH: Self = Self(49);
    pub const BIL: Self = Self(50);
    pub const BIOR: Self = Self(51);
    pub const BIT: Self = Self(52);
    pub const BITA: Self = Self(53);
    pub const BITB: Self = Self(54);
    pub const BITD: Self = Self(55);
    pub const BITMD: Self = Self(56);
    pub const BLE: Self = Self(57);
    pub const BLS: Self = Self(58);
    pub const BLT: Self = Self(59);
    pub const BMC: Self = Self(60);
    pub const BMI: Self = Self(61);
    pub const BMS: Self = Self(62);
    pub const BNE: Self = Self(63);
    pub const BOR: Self = Self(64);
    pub const BPL: Self = Self(65);
    pub const BRCLR: Self = Self(66);
    pub const BRSET: Self = Self(67);
    pub const BRA: Self = Self(68);
    pub const BRN: Self = Self(69);
    pub const BSET: Self = Self(70);
    pub const BSR: Self = Self(71);
    pub const BVC: Self = Self(72);
    pub const BVS: Self = Self(73);
    pub const CALL: Self = Self(74);
    pub const CBA: Self = Self(75);
    pub const CBEQ: Self = Self(76);
    pub const CBEQA: Self = Self(77);
    pub const CBEQX: Self = Self(78);
    pub const CLC: Self = Self(79);
    pub const CLI: Self = Self(80);
    pub const CLR: Self = Self(81);
    pub const CLRA: Self = Self(82);
    pub const CLRB: Self = Self(83);
    pub const CLRD: Self = Self(84);
    pub const CLRE: Self = Self(85);
    pub const CLRF: Self = Self(86);
    pub const CLRH: Self = Self(87);
    pub const CLRW: Self = Self(88);
    pub const CLRX: Self = Self(89);
    pub const CLV: Self = Self(90);
    pub const CMP: Self = Self(91);
    pub const CMPA: Self = Self(92);
    pub const CMPB: Self = Self(93);
    pub const CMPD: Self = Self(94);
    pub const CMPE: Self = Self(95);
    pub const CMPF: Self = Self(96);
    pub const CMPR: Self = Self(97);
    pub const CMPS: Self = Self(98);
    pub const CMPU: Self = Self(99);
    pub const CMPW: Self = Self(100);
    pub const CMPX: Self = Self(101);
    pub const CMPY: Self = Self(102);
    pub const COM: Self = Self(103);
    pub const COMA: Self = Self(104);
    pub const COMB: Self = Self(105);
    pub const COMD: Self = Self(106);
    pub const COME: Self = Self(107);
    pub const COMF: Self = Self(108);
    pub const COMW: Self = Self(109);
    pub const COMX: Self = Self(110);
    pub const CPD: Self = Self(111);
    pub const CPHX: Self = Self(112);
    pub const CPS: Self = Self(113);
    pub const CPX: Self = Self(114);
    pub const CPY: Self = Self(115);
    pub const CWAI: Self = Self(116);
    pub const DAA: Self = Self(117);
    pub const DBEQ: Self = Self(118);
    pub const DBNE: Self = Self(119);
    pub const DBNZ: Self = Self(120);
    pub const DBNZA: Self = Self(121);
    pub const DBNZX: Self = Self(122);
    pub const DEC: Self = Self(123);
    pub const DECA: Self = Self(124);
    pub const DECB: Self = Self(125);
    pub const DECD: Self = Self(126);
    pub const DECE: Self = Self(127);
    pub const DECF: Self = Self(128);
    pub const DECW: Self = Self(129);
    pub const DECX: Self = Self(130);
    pub const DES: Self = Self(131);
    pub const DEX: Self = Self(132);
    pub const DEY: Self = Self(133);
    pub const DIV: Self = Self(134);
    pub const DIVD: Self = Self(135);
    pub const DIVQ: Self = Self(136);
    pub const EDIV: Self = Self(137);
    pub const EDIVS: Self = Self(138);
    pub const EIM: Self = Self(139);
    pub const EMACS: Self = Self(140);
    pub const EMAXD: Self = Self(141);
    pub const EMAXM: Self = Self(142);
    pub const EMIND: Self = Self(143);
    pub const EMINM: Self = Self(144);
    pub const EMUL: Self = Self(145);
    pub const EMULS: Self = Self(146);
    pub const EOR: Self = Self(147);
    pub const EORA: Self = Self(148);
    pub const EORB: Self = Self(149);
    pub const EORD: Self = Self(150);
    pub const EORR: Self = Self(151);
    pub const ETBL: Self = Self(152);
    pub const EXG: Self = Self(153);
    pub const FDIV: Self = Self(154);
    pub const IBEQ: Self = Self(155);
    pub const IBNE: Self = Self(156);
    pub const IDIV: Self = Self(157);
    pub const IDIVS: Self = Self(158);
    pub const ILLGL: Self = Self(159);
    pub const INC: Self = Self(160);
    pub const INCA: Self = Self(161);
    pub const INCB: Self = Self(162);
    pub const INCD: Self = Self(163);
    pub const INCE: Self = Self(164);
    pub const INCF: Self = Self(165);
    pub const INCW: Self = Self(166);
    pub const INCX: Self = Self(167);
    pub const INS: Self = Self(168);
    pub const INX: Self = Self(169);
    pub const INY: Self = Self(170);
    pub const JMP: Self = Self(171);
    pub const JSR: Self = Self(172);
    pub const LBCC: Self = Self(173);
    pub const LBCS: Self = Self(174);
    pub const LBEQ: Self = Self(175);
    pub const LBGE: Self = Self(176);
    pub const LBGT: Self = Self(177);
    pub const LBHI: Self = Self(178);
    pub const LBLE: Self = Self(179);
    pub const LBLS: Self = Self(180);
    pub const LBLT: Self = Self(181);
    pub const LBMI: Self = Self(182);
    pub const LBNE: Self = Self(183);
    pub const LBPL: Self = Self(184);
    pub const LBRA: Self = Self(185);
    pub const LBRN: Self = Self(186);
    pub const LBSR: Self = Self(187);
    pub const LBVC: Self = Self(188);
    pub const LBVS: Self = Self(189);
    pub const LDA: Self = Self(190);
    pub const LDAA: Self = Self(191);
    pub const LDAB: Self = Self(192);
    pub const LDB: Self = Self(193);
    pub const LDBT: Self = Self(194);
    pub const LDD: Self = Self(195);
    pub const LDE: Self = Self(196);
    pub const LDF: Self = Self(197);
    pub const LDHX: Self = Self(198);
    pub const LDMD: Self = Self(199);
    pub const LDQ: Self = Self(200);
    pub const LDS: Self = Self(201);
    pub const LDU: Self = Self(202);
    pub const LDW: Self = Self(203);
    pub const LDX: Self = Self(204);
    pub const LDY: Self = Self(205);
    pub const LEAS: Self = Self(206);
    pub const LEAU: Self = Self(207);
    pub const LEAX: Self = Self(208);
    pub const LEAY: Self = Self(209);
    pub const LSL: Self = Self(210);
    pub const LSLA: Self = Self(211);
    pub const LSLB: Self = Self(212);
    pub const LSLD: Self = Self(213);
    pub const LSLX: Self = Self(214);
    pub const LSR: Self = Self(215);
    pub const LSRA: Self = Self(216);
    pub const LSRB: Self = Self(217);
    pub const LSRD: Self = Self(218);
    pub const LSRW: Self = Self(219);
    pub const LSRX: Self = Self(220);
    pub const MAXA: Self = Self(221);
    pub const MAXM: Self = Self(222);
    pub const MEM: Self = Self(223);
    pub const MINA: Self = Self(224);
    pub const MINM: Self = Self(225);
    pub const MOV: Self = Self(226);
    pub const MOVB: Self = Self(227);
    pub const MOVW: Self = Self(228);
    pub const MUL: Self = Self(229);
    pub const MULD: Self = Self(230);
    pub const NEG: Self = Self(231);
    pub const NEGA: Self = Self(232);
    pub const NEGB: Self = Self(233);
    pub const NEGD: Self = Self(234);
    pub const NEGX: Self = Self(235);
    pub const NOP: Self = Self(236);
    pub const NSA: Self = Self(237);
    pub const OIM: Self = Self(238);
    pub const ORA: Self = Self(239);
    pub const ORAA: Self = Self(240);
    pub const ORAB: Self = Self(241);
    pub const ORB: Self = Self(242);
    pub const ORCC: Self = Self(243);
    pub const ORD: Self = Self(244);
    pub const ORR: Self = Self(245);
    pub const PSHA: Self = Self(246);
    pub const PSHB: Self = Self(247);
    pub const PSHC: Self = Self(248);
    pub const PSHD: Self = Self(249);
    pub const PSHH: Self = Self(250);
    pub const PSHS: Self = Self(251);
    pub const PSHSW: Self = Self(252);
    pub const PSHU: Self = Self(253);
    pub const PSHUW: Self = Self(254);
    pub const PSHX: Self = Self(255);
    pub const PSHY: Self = Self(256);
    pub const PULA: Self = Self(257);
    pub const PULB: Self = Self(258);
    pub const PULC: Self = Self(259);
    pub const PULD: Self = Self(260);
    pub const PULH: Self = Self(261);
    pub const PULS: Self = Self(262);
    pub const PULSW: Self = Self(263);
    pub const PULU: Self = Self(264);
    pub const PULUW: Self = Self(265);
    pub const PULX: Self = Self(266);
    pub const PULY: Self = Self(267);
    pub const REV: Self = Self(268);
    pub const REVW: Self = Self(269);
    pub const ROL: Self = Self(270);
    pub const ROLA: Self = Self(271);
    pub const ROLB: Self = Self(272);
    pub const ROLD: Self = Self(273);
    pub const ROLW: Self = Self(274);
    pub const ROLX: Self = Self(275);
    pub const ROR: Self = Self(276);
    pub const RORA: Self = Self(277);
    pub const RORB: Self = Self(278);
    pub const RORD: Self = Self(279);
    pub const RORW: Self = Self(280);
    pub const RORX: Self = Self(281);
    pub const RSP: Self = Self(282);
    pub const RTC: Self = Self(283);
    pub const RTI: Self = Self(284);
    pub const RTS: Self = Self(285);
    pub const SBA: Self = Self(286);
    pub const SBC: Self = Self(287);
    pub const SBCA: Self = Self(288);
    pub const SBCB: Self = Self(289);
    pub const SBCD: Self = Self(290);
    pub const SBCR: Self = Self(291);
    pub const SEC: Self = Self(292);
    pub const SEI: Self = Self(293);
    pub const SEV: Self = Self(294);
    pub const SEX: Self = Self(295);
    pub const SEXW: Self = Self(296);
    pub const SLP: Self = Self(297);
    pub const STA: Self = Self(298);
    pub const STAA: Self = Self(299);
    pub const STAB: Self = Self(300);
    pub const STB: Self = Self(301);
    pub const STBT: Self = Self(302);
    pub const STD: Self = Self(303);
    pub const STE: Self = Self(304);
    pub const STF: Self = Self(305);
    pub const STOP: Self = Self(306);
    pub const STHX: Self = Self(307);
    pub const STQ: Self = Self(308);
    pub const STS: Self = Self(309);
    pub const STU: Self = Self(310);
    pub const STW: Self = Self(311);
    pub const STX: Self = Self(312);
    pub const STY: Self = Self(313);
    pub const SUB: Self = Self(314);
    pub const SUBA: Self = Self(315);
    pub const SUBB: Self = Self(316);
    pub const SUBD: Self = Self(317);
    pub const SUBE: Self = Self(318);
    pub const SUBF: Self = Self(319);
    pub const SUBR: Self = Self(320);
    pub const SUBW: Self = Self(321);
    pub const SWI: Self = Self(322);
    pub const SWI2: Self = Self(323);
    pub const SWI3: Self = Self(324);
    pub const SYNC: Self = Self(325);
    pub const TAB: Self = Self(326);
    pub const TAP: Self = Self(327);
    pub const TAX: Self = Self(328);
    pub const TBA: Self = Self(329);
    pub const TBEQ: Self = Self(330);
    pub const TBL: Self = Self(331);
    pub const TBNE: Self = Self(332);
    pub const TEST: Self = Self(333);
    pub const TFM: Self = Self(334);
    pub const TFR: Self = Self(335);
    pub const TIM: Self = Self(336);
    pub const TPA: Self = Self(337);
    pub const TST: Self = Self(338);
    pub const TSTA: Self = Self(339);
    pub const TSTB: Self = Self(340);
    pub const TSTD: Self = Self(341);
    pub const TSTE: Self = Self(342);
    pub const TSTF: Self = Self(343);
    pub const TSTW: Self = Self(344);
    pub const TSTX: Self = Self(345);
    pub const TSX: Self = Self(346);
    pub const TSY: Self = Self(347);
    pub const TXA: Self = Self(348);
    pub const TXS: Self = Self(349);
    pub const TYS: Self = Self(350);
    pub const WAI: Self = Self(351);
    pub const WAIT: Self = Self(352);
    pub const WAV: Self = Self(353);
    pub const WAVR: Self = Self(354);
    pub const XGDX: Self = Self(355);
    pub const XGDY: Self = Self(356);
    pub fn name(self) -> Option<&'static str> {
        const NAMES:&[&str] = &["invld","aba","abx","aby","adc","adca","adcb","adcd","adcr","add","adda","addb","addd","adde","addf","addr","addw","aim","ais","aix","and","anda","andb","andcc","andd","andr","asl","asla","aslb","asld","asr","asra","asrb","asrd","asrx","band","bcc","bclr","bcs","beor","beq","bge","bgnd","bgt","bhcc","bhcs","bhi","biand","bieor","bih","bil","bior","bit","bita","bitb","bitd","bitmd","ble","bls","blt","bmc","bmi","bms","bne","bor","bpl","brclr","brset","bra","brn","bset","bsr","bvc","bvs","call","cba","cbeq","cbeqa","cbeqx","clc","cli","clr","clra","clrb","clrd","clre","clrf","clrh","clrw","clrx","clv","cmp","cmpa","cmpb","cmpd","cmpe","cmpf","cmpr","cmps","cmpu","cmpw","cmpx","cmpy","com","coma","comb","comd","come","comf","comw","comx","cpd","cphx","cps","cpx","cpy","cwai","daa","dbeq","dbne","dbnz","dbnza","dbnzx","dec","deca","decb","decd","dece","decf","decw","decx","des","dex","dey","div","divd","divq","ediv","edivs","eim","emacs","emaxd","emaxm","emind","eminm","emul","emuls","eor","eora","eorb","eord","eorr","etbl","exg","fdiv","ibeq","ibne","idiv","idivs","illgl","inc","inca","incb","incd","ince","incf","incw","incx","ins","inx","iny","jmp","jsr","lbcc","lbcs","lbeq","lbge","lbgt","lbhi","lble","lbls","lblt","lbmi","lbne","lbpl","lbra","lbrn","lbsr","lbvc","lbvs","lda","ldaa","ldab","ldb","ldbt","ldd","lde","ldf","ldhx","ldmd","ldq","lds","ldu","ldw","ldx","ldy","leas","leau","leax","leay","lsl","lsla","lslb","lsld","lslx","lsr","lsra","lsrb","lsrd","lsrw","lsrx","maxa","maxm","mem","mina","minm","mov","movb","movw","mul","muld","neg","nega","negb","negd","negx","nop","nsa","oim","ora","oraa","orab","orb","orcc","ord","orr","psha","pshb","pshc","pshd","pshh","pshs","pshsw","pshu","pshuw","pshx","pshy","pula","pulb","pulc","puld","pulh","puls","pulsw","pulu","puluw","pulx","puly","rev","revw","rol","rola","rolb","rold","rolw","rolx","ror","rora","rorb","rord","rorw","rorx","rsp","rtc","rti","rts","sba","sbc","sbca","sbcb","sbcd","sbcr","sec","sei","sev","sex","sexw","slp","sta","staa","stab","stb","stbt","std","ste","stf","stop","sthx","stq","sts","stu","stw","stx","sty","sub","suba","subb","subd","sube","subf","subr","subw","swi","swi2","swi3","sync","tab","tap","tax","tba","tbeq","tbl","tbne","test","tfm","tfr","tim","tpa","tst","tsta","tstb","tstd","tste","tstf","tstw","tstx","tsx","tsy","txa","txs","tys","wai","wait","wav","wavr","xgdx","xgdy"];
        NAMES.get(self.0 as usize).copied()
    }
}
static PROPS:&[Props] = &[
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:253, regs:[R::B,R::A], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::B,R::X], cc:false, extra:&[] },
    Props { group:0, access:253, regs:[R::B,R::Y], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::HX,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::CC,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:85, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::MD,R::INVALID], cc:true, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:5, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:5, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:2, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3)] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:2, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3)] },
    Props { group:0, access:85, regs:[R::B,R::A], cc:true, extra:&[] },
    Props { group:1, access:5, regs:[R::A,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:5, regs:[R::A,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:5, regs:[R::X,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::H,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::S,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::U,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::HX,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::S,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::S,3),(R::PC,1),(R::U,1),(R::Y,1),(R::X,1),(R::DP,1),(R::D,1),(R::CC,1)] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,3)] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:3, regs:[R::A,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:3, regs:[R::X,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,3),(R::H,3),(R::X,1)] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::Q,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::Y,3),(R::X,1)] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::Y,3),(R::X,1)] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::X,3),(R::Y,1)] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,1)] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,1)] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::Y,3)] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::Y,3)] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,2),(R::B,3)] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::X,3)] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::X,3)] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::D,3),(R::X,3)] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:2, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3)] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:2, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3)] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:1, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::HX,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::MD,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::Q,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::S,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::U,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::U,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::X,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:86, regs:[R::Y,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,1)] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::X,3),(R::Y,3),(R::A,1)] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,1)] },
    Props { group:0, access:169, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,3),(R::B,3)] },
    Props { group:0, access:91, regs:[R::D,R::INVALID], cc:true, extra:&[(R::D,3),(R::W,2)] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::CC,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::A,R::INVALID], cc:false, extra:&[(R::A,1),(R::S,3)] },
    Props { group:0, access:253, regs:[R::B,R::INVALID], cc:false, extra:&[(R::B,1),(R::S,3)] },
    Props { group:0, access:253, regs:[R::CC,R::INVALID], cc:false, extra:&[(R::CC,1),(R::S,3)] },
    Props { group:0, access:253, regs:[R::D,R::INVALID], cc:false, extra:&[(R::D,1),(R::S,3)] },
    Props { group:0, access:253, regs:[R::H,R::INVALID], cc:false, extra:&[(R::H,1),(R::S,3)] },
    Props { group:0, access:87, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::S,R::W], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::U,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::U,R::W], cc:false, extra:&[] },
    Props { group:0, access:253, regs:[R::X,R::INVALID], cc:false, extra:&[(R::X,1),(R::S,3)] },
    Props { group:0, access:253, regs:[R::Y,R::INVALID], cc:false, extra:&[(R::Y,1),(R::S,3)] },
    Props { group:0, access:254, regs:[R::A,R::INVALID], cc:false, extra:&[(R::A,2),(R::S,3)] },
    Props { group:0, access:254, regs:[R::B,R::INVALID], cc:false, extra:&[(R::B,2),(R::S,3)] },
    Props { group:0, access:254, regs:[R::CC,R::INVALID], cc:false, extra:&[(R::CC,2),(R::S,3)] },
    Props { group:0, access:254, regs:[R::D,R::INVALID], cc:false, extra:&[(R::D,2),(R::S,3)] },
    Props { group:0, access:254, regs:[R::H,R::INVALID], cc:false, extra:&[(R::H,2),(R::S,3)] },
    Props { group:0, access:171, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:171, regs:[R::S,R::W], cc:false, extra:&[] },
    Props { group:0, access:171, regs:[R::U,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:171, regs:[R::U,R::W], cc:false, extra:&[] },
    Props { group:0, access:254, regs:[R::X,R::INVALID], cc:false, extra:&[(R::X,2),(R::S,3)] },
    Props { group:0, access:254, regs:[R::Y,R::INVALID], cc:false, extra:&[(R::Y,2),(R::S,3)] },
    Props { group:0, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,3),(R::X,3),(R::Y,1)] },
    Props { group:0, access:255, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,3),(R::X,3),(R::Y,3)] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::S,R::INVALID], cc:false, extra:&[] },
    Props { group:3, access:171, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3),(R::PC,2)] },
    Props { group:5, access:171, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3),(R::CC,2),(R::B,2),(R::A,2),(R::DP,2),(R::X,2),(R::Y,2),(R::U,2),(R::PC,2)] },
    Props { group:3, access:171, regs:[R::INVALID,R::INVALID], cc:false, extra:&[(R::S,3),(R::PC,2)] },
    Props { group:0, access:253, regs:[R::B,R::A], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:86, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,2),(R::B,1)] },
    Props { group:0, access:169, regs:[R::W,R::INVALID], cc:true, extra:&[(R::W,1),(R::D,2)] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:213, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::HX,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::Q,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::S,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::U,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::Y,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:87, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:4, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::S,3),(R::PC,3),(R::U,1),(R::Y,1),(R::X,1),(R::DP,1),(R::A,1),(R::B,1),(R::CC,1)] },
    Props { group:4, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::S,3),(R::PC,3),(R::U,1),(R::Y,1),(R::X,1),(R::DP,1),(R::A,1),(R::B,1),(R::CC,1)] },
    Props { group:4, access:95, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::S,3),(R::PC,3),(R::U,1),(R::Y,1),(R::X,1),(R::DP,1),(R::A,1),(R::B,1),(R::CC,1)] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::A,R::B], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::A,R::CC], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::A,R::X], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::B,R::A], cc:true, extra:&[] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:253, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,2),(R::B,1)] },
    Props { group:1, access:3, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::INVALID,R::INVALID], cc:false, extra:&[] },
    Props { group:0, access:85, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::CC,R::A], cc:false, extra:&[] },
    Props { group:0, access:85, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::A,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::B,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::D,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::E,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::F,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::W,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:85, regs:[R::X,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:169, regs:[R::S,R::HX], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::S,R::Y], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::X,R::A], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::HX,R::S], cc:false, extra:&[] },
    Props { group:0, access:169, regs:[R::Y,R::S], cc:false, extra:&[] },
    Props { group:0, access:87, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::S,3),(R::PC,1),(R::X,1),(R::A,1),(R::B,1),(R::CC,1)] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,1),(R::B,3),(R::X,3),(R::Y,3)] },
    Props { group:0, access:0, regs:[R::INVALID,R::INVALID], cc:true, extra:&[(R::A,1),(R::B,3),(R::X,3),(R::Y,3)] },
    Props { group:0, access:255, regs:[R::D,R::X], cc:false, extra:&[] },
    Props { group:0, access:255, regs:[R::D,R::Y], cc:false, extra:&[] },
];
#[derive(Copy,Clone,PartialEq,Eq,Debug)]
enum Handler {Illgl,Rel8,Rel16,Imm8,Imm16,Imm32,Dir,Ext,IdxX,IdxY,Idx09,Inh,Rr09,Rbits,Bitmv,Tfm,Opidx,Opidxdr,IdxX0,IdxX16,Imm8rel,IdxS,IdxS16,IdxXp,IdxX0p,Idx12,Idx12s,Rr12,Loop,Index,Imm8i12x,Imm16i12x,Exti12x}
static SIZE_M6800:[u8;22]=[0,1,1,0,0,0,0,0,1,0,0,0,0,2,0,2,0,0,0,2,0,0];
static SIZE_M6805:[u8;22]=[0,1,0,0,0,0,0,0,1,0,0,0,0,1,0,2,0,0,0,2,0,0];
static SIZE_M6808:[u8;22]=[0,1,0,0,0,0,0,0,1,0,0,2,1,1,0,2,0,0,0,2,0,0];
static SIZE_M6801:[u8;22]=[0,1,1,0,0,0,2,0,1,0,0,0,0,2,0,2,0,0,0,2,0,0];
static SIZE_M6811:[u8;22]=[0,1,1,0,0,0,2,0,1,0,0,0,0,2,2,2,0,0,0,2,0,0];
static SIZE_CPU12:[u8;22]=[0,1,1,0,0,0,2,0,1,0,0,0,0,2,2,2,0,0,0,2,2,2];
static SIZE_M6809:[u8;22]=[0,1,1,0,0,0,2,0,1,1,0,0,0,2,2,2,2,0,0,2,0,0];
static SIZE_HD6309:[u8;22]=[0,1,1,1,1,1,2,2,1,1,1,0,0,2,2,2,2,2,4,2,0,0];
static PAGE_6301_00:[u16;256]=[0,1,0,0,2,3,4,5,6,7,8,9,10,11,12,13,14,15,0,0,0,0,16,17,18,19,20,21,0,0,0,0,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,0,0,55,56,0,57,58,59,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,70,71,72,0,73,74,0,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,0,115,116,117,118,119,120,121,0,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,0,177,178,179,180,181,0,182,0,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230];
static CPU_6301:Tables=Tables{ pages:&[(0,&PAGE_6301_00)],sizes:&SIZE_M6801 };
static PAGE_6309_00:[u16;256]=[231,94,93,232,233,97,234,235,236,237,238,103,239,240,241,242,0,0,1,243,244,0,245,246,0,19,247,0,248,249,250,251,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,252,253,254,255,256,257,258,259,0,47,48,49,260,51,0,53,54,0,0,55,56,0,57,58,261,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,262,71,72,0,73,74,0,75,263,264,265,266,267,268,269,270,271,272,273,274,275,276,277,278,92,279,280,95,96,281,98,99,282,101,102,283,104,105,106,107,108,109,110,111,112,113,284,0,115,116,285,118,286,120,182,0,122,123,124,125,126,127,287,288,130,131,289,133,290,135,197,198,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,154,155,156,157,158,159,307,308,162,163,309,165,310,167,229,230,170,171,172,173,174,175,311,0,177,178,312,180,181,313,314,0,183,184,185,186,187,188,315,316,191,192,317,194,195,196,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,215,216,217,218,219,220,336,337,223,224,338,226,227,228,339,340];
static PAGE_6309_10:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,356,357,358,359,360,361,362,363,364,365,366,367,0,0,0,368,369,0,0,370,2,0,371,372,373,374,375,0,376,377,0,378,0,0,0,379,380,0,381,0,0,382,383,0,384,385,0,386,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,387,388,389,390,391,392,393,0,394,395,396,397,398,0,399,0,400,401,402,403,404,405,406,407,408,409,410,411,412,0,413,414,415,416,417,418,419,420,421,422,423,424,425,426,427,0,428,429,430,431,432,433,434,435,436,437,438,439,440,441,442,0,443,444,0,0,0,0,0,0,0,0,0,0,0,0,0,0,121,0,0,0,0,0,0,0,0,0,0,0,0,0,445,446,136,137,0,0,0,0,0,0,0,0,0,0,0,0,447,448,449,450,0,0,0,0,0,0,0,0,0,0,0,0,451,452,168,169];
static PAGE_6309_11:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,453,454,455,456,457,458,459,460,461,461,461,461,462,463,0,464,0,0,0,465,0,0,0,0,0,0,466,0,467,468,0,469,0,0,0,470,0,0,0,0,0,0,471,0,472,473,0,474,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,475,476,0,477,0,0,478,0,0,0,0,479,480,481,482,483,484,485,0,486,0,0,487,488,0,0,0,489,490,491,492,493,494,495,0,496,0,0,497,498,0,0,0,499,500,501,502,503,504,505,0,506,0,0,507,508,0,0,0,509,510,511,512,513,514,515,0,0,0,0,516,0,0,0,0,517,0,0,0,0,518,519,0,0,0,0,520,521,0,0,0,522,0,0,0,0,523,524,0,0,0,0,525,526,0,0,0,527,0,0,0,0,528,529,0,0,0,0,530,531,0,0,0,532,0,0,0,0];
static CPU_6309:Tables=Tables{ pages:&[(0,&PAGE_6309_00),(16,&PAGE_6309_10),(17,&PAGE_6309_11)],sizes:&SIZE_HD6309 };
static PAGE_6800_00:[u16;256]=[0,1,0,0,0,0,4,5,6,7,8,9,10,11,12,13,14,15,0,0,0,0,16,17,0,19,0,21,0,0,0,0,22,0,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,0,47,0,49,0,0,52,53,54,0,0,55,56,0,57,58,59,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,70,71,72,0,73,74,0,75,76,0,0,79,80,0,82,83,84,85,86,0,88,89,90,91,92,0,0,95,96,0,98,99,100,101,102,0,104,105,106,107,108,109,110,0,112,113,114,0,115,116,117,118,119,120,121,0,122,123,124,0,126,127,128,129,130,131,132,133,134,0,136,137,138,139,140,0,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,0,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,0,174,175,176,0,177,178,179,180,0,0,182,0,183,184,185,0,187,188,189,190,191,192,193,194,0,0,197,198,199,200,201,0,203,204,205,206,207,208,209,210,0,0,213,214,215,216,217,0,219,220,221,222,223,224,225,226,0,0,229,230];
static CPU_6800:Tables=Tables{ pages:&[(0,&PAGE_6800_00)],sizes:&SIZE_M6800 };
static PAGE_6801_00:[u16;256]=[0,1,0,0,2,3,4,5,6,7,8,9,10,11,12,13,14,15,0,0,0,0,16,17,0,19,0,21,0,0,0,0,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,0,0,55,56,0,57,58,59,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,70,71,72,0,73,74,0,75,76,0,0,79,80,0,82,83,84,85,86,0,88,89,90,91,92,0,0,95,96,0,98,99,100,101,102,0,104,105,106,107,108,109,110,111,112,113,114,0,115,116,117,118,119,120,121,0,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,0,177,178,179,180,181,0,182,0,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230];
static CPU_6801:Tables=Tables{ pages:&[(0,&PAGE_6801_00)],sizes:&SIZE_M6801 };
static PAGE_6805_00:[u16;256]=[533,534,533,534,533,534,533,534,533,534,533,534,533,534,533,534,535,536,535,536,535,536,535,536,535,536,535,536,535,536,535,536,22,23,24,25,26,27,28,29,537,538,32,33,539,540,541,542,231,0,0,232,233,0,234,235,236,237,238,0,239,240,0,242,54,0,51,55,56,0,57,58,261,60,61,0,62,63,0,64,543,0,0,544,545,0,546,547,548,549,550,0,551,552,0,553,76,0,0,79,80,0,82,83,554,85,86,0,88,89,0,91,555,0,0,556,557,0,558,559,560,561,562,0,563,564,0,565,49,47,0,53,0,0,0,0,0,0,0,0,0,0,566,567,0,0,0,0,0,0,0,568,10,11,12,13,569,1,0,570,571,572,573,574,575,576,284,0,577,578,285,579,0,120,580,0,581,582,583,134,584,585,287,288,586,587,289,588,241,135,197,198,589,590,591,166,592,593,307,308,594,595,309,596,106,167,229,230,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,150,616,617,618,619,620,621,622,623,90,151,213,214,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639];
static CPU_6805:Tables=Tables{ pages:&[(0,&PAGE_6805_00)],sizes:&SIZE_M6805 };
static PAGE_6808_00:[u16;256]=[533,534,533,534,533,534,533,534,533,534,533,534,533,534,533,534,535,536,535,536,535,536,535,536,535,536,535,536,535,536,535,536,22,23,24,25,26,27,28,29,537,538,32,33,539,540,541,542,231,640,0,232,233,641,234,235,236,237,238,642,239,240,0,242,54,643,51,55,56,644,57,58,261,60,61,645,62,63,646,64,543,647,648,544,545,649,546,547,548,549,550,650,551,552,651,553,76,652,653,79,80,654,82,83,554,85,86,655,88,89,656,91,555,657,19,556,557,658,558,559,560,561,562,659,563,564,660,565,49,47,0,53,4,5,40,44,46,50,661,662,663,0,566,567,34,35,36,37,43,38,0,568,10,11,12,13,569,1,0,570,571,572,573,574,575,576,284,664,577,578,285,579,0,120,580,665,581,582,583,134,584,585,287,288,586,587,289,588,241,135,197,198,589,590,591,166,592,593,307,308,594,595,309,596,106,167,229,230,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,150,616,617,618,619,620,621,622,623,90,151,213,214,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639];
static PAGE_6808_9E:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,666,667,0,668,669,0,670,671,672,673,674,675,676,677,0,678,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,679,680,681,682,683,684,685,686,687,688,689,690,0,0,691,692,693,694,695,696,697,698,699,700,701,702,703,704,0,0,705,706,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
static CPU_6808:Tables=Tables{ pages:&[(0,&PAGE_6808_00),(158,&PAGE_6808_9E)],sizes:&SIZE_M6808 };
static PAGE_6809_00:[u16;256]=[231,0,0,232,233,0,234,235,236,237,238,0,239,240,241,242,0,0,1,243,0,0,245,246,0,19,247,0,248,249,250,251,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,252,253,254,255,256,257,258,259,0,47,48,49,260,51,0,53,54,0,0,55,56,0,57,58,261,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,262,71,72,0,73,74,0,75,263,0,0,266,267,0,269,270,271,272,273,0,275,276,277,278,92,0,0,95,96,0,98,99,282,101,102,0,104,105,106,107,108,109,110,111,112,113,284,0,115,116,285,118,286,120,182,0,122,123,124,125,126,127,287,288,130,131,289,133,290,135,197,198,291,292,293,294,295,296,297,298,299,300,301,302,303,304,305,306,154,155,156,157,158,159,307,308,162,163,309,165,310,167,229,230,170,171,172,173,174,175,311,0,177,178,312,180,181,0,314,0,183,184,185,186,187,188,315,316,191,192,317,194,195,196,318,319,320,321,322,323,324,325,326,327,328,329,330,331,332,333,334,335,215,216,217,218,219,220,336,337,223,224,338,226,227,228,339,340];
static PAGE_6809_10:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,368,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,390,0,0,0,0,0,0,0,0,398,0,399,0,0,0,0,403,0,0,0,0,0,0,0,0,412,0,413,414,0,0,0,418,0,0,0,0,0,0,0,0,427,0,428,429,0,0,0,433,0,0,0,0,0,0,0,0,442,0,443,444,0,0,0,0,0,0,0,0,0,0,0,0,0,0,121,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,136,137,0,0,0,0,0,0,0,0,0,0,0,0,0,0,449,450,0,0,0,0,0,0,0,0,0,0,0,0,0,0,168,169];
static PAGE_6809_11:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,464,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,477,0,0,0,0,0,0,0,0,480,0,0,0,0,0,0,486,0,0,0,0,0,0,0,0,490,0,0,0,0,0,0,496,0,0,0,0,0,0,0,0,500,0,0,0,0,0,0,506,0,0,0,0,0,0,0,0,510,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
static CPU_6809:Tables=Tables{ pages:&[(0,&PAGE_6809_00),(16,&PAGE_6809_10),(17,&PAGE_6809_11)],sizes:&SIZE_M6809 };
static PAGE_6811_00:[u16;256]=[707,1,708,709,2,3,4,5,6,7,8,9,10,11,12,13,14,15,710,711,712,713,16,17,0,19,0,21,714,715,716,717,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,0,0,55,56,0,57,58,59,60,61,0,62,63,0,64,65,0,0,66,67,0,68,69,70,71,72,0,73,74,0,75,76,0,0,79,80,0,82,83,84,85,86,0,88,89,90,91,92,0,0,95,96,0,98,99,100,101,102,0,104,105,106,107,108,109,110,111,112,113,114,0,115,116,117,118,119,120,121,18,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,0,177,178,179,180,181,0,182,566,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230];
static PAGE_6811_18:[u16;256]=[0,0,0,0,0,0,0,0,718,719,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,720,721,722,723,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,724,0,0,0,0,725,0,0,726,0,727,0,728,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,729,0,0,730,731,0,732,733,734,735,736,0,737,738,739,740,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,741,0,0,742,0,0,0,0,0,0,0,0,0,0,0,0,743,0,0,0,744,745,746,747,748,749,750,751,752,753,754,755,756,757,758,759,0,0,0,0,0,0,0,0,0,0,0,0,760,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,399,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,413,414,761,762,763,764,765,766,767,768,769,770,771,772,773,774,775,776,0,0,0,0,0,0,0,0,0,0,0,0,0,0,443,444];
static PAGE_6811_1A:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,777,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,778,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,779,0,0,0,0,0,0,0,0,780,0,0,0,0,0,0,781,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,782,783,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
static PAGE_6811_CD:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,784,0,0,0,0,0,0,0,0,785,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,786,787,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
static CPU_6811:Tables=Tables{ pages:&[(0,&PAGE_6811_00),(24,&PAGE_6811_18),(26,&PAGE_6811_1A),(205,&PAGE_6811_CD)],sizes:&SIZE_M6811 };
static PAGE_CPU12_00:[u16;256]=[788,789,718,719,790,791,106,120,6,7,792,49,793,794,795,796,248,797,51,798,247,799,167,135,0,800,801,802,803,804,805,806,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,46,726,40,41,50,728,44,45,807,808,809,810,811,47,52,53,54,55,62,61,56,60,57,58,59,2,812,813,712,713,710,711,65,66,73,72,67,71,68,69,70,3,129,190,196,414,198,137,814,815,816,817,818,819,820,821,822,823,824,825,826,827,828,829,92,95,104,102,96,101,98,99,100,107,161,222,228,444,230,169,108,109,110,111,112,113,114,64,115,116,117,118,777,741,119,830,122,123,124,125,126,127,128,63,130,131,132,133,778,743,134,831,832,833,834,835,836,837,838,1,839,840,841,842,843,844,845,846,154,155,156,157,158,159,160,847,162,163,164,165,781,760,166,848,170,171,172,173,174,175,176,75,177,178,179,180,181,399,182,121,183,184,185,186,187,188,189,74,191,192,193,194,195,413,197,136,849,850,851,852,853,854,855,856,857,858,859,860,861,862,863,864,154,155,156,218,158,159,160,105,162,163,164,165,227,443,229,168];
static PAGE_CPU12_18:[u16;256]=[865,866,867,868,869,870,21,19,871,872,873,874,875,876,16,17,708,709,877,878,879,880,14,15,881,882,883,884,885,886,887,888,245,341,342,343,344,345,346,347,348,349,350,351,352,353,354,355,0,0,0,0,0,0,0,0,0,0,889,890,891,892,566,893,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0];
static CPU_CPU12:Tables=Tables{ pages:&[(0,&PAGE_CPU12_00),(24,&PAGE_CPU12_18)],sizes:&SIZE_CPU12 };
static PAGE_HCS08_00:[u16;256]=[533,534,533,534,533,534,533,534,533,534,533,534,533,534,533,534,535,536,535,536,535,536,535,536,535,536,535,536,535,536,535,536,22,23,24,25,26,27,28,29,537,538,32,33,539,540,541,542,231,640,894,232,233,641,234,235,236,237,238,642,239,240,895,242,54,643,51,55,56,644,57,58,261,60,61,645,62,63,646,64,543,647,648,544,545,649,546,547,548,549,550,650,551,552,651,553,76,652,653,79,80,654,82,83,554,85,86,655,88,89,656,91,555,657,19,556,557,658,558,559,560,561,562,659,563,564,660,565,49,47,788,53,4,5,40,44,46,50,661,662,663,0,566,567,34,35,36,37,43,38,896,568,10,11,12,13,569,1,0,570,571,572,573,574,575,576,284,664,577,578,285,579,0,120,580,665,581,582,583,134,584,585,287,288,586,587,289,588,241,135,197,198,589,590,591,166,592,593,307,308,594,595,309,596,106,167,229,230,597,598,599,600,601,602,603,604,605,606,607,608,609,610,611,612,613,614,615,150,616,617,618,619,620,621,622,623,90,151,213,214,624,625,626,627,628,629,630,631,632,633,634,635,636,637,638,639];
static PAGE_HCS08_9E:[u16;256]=[0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,666,667,0,668,669,0,670,671,672,673,674,675,676,677,0,678,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,897,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,898,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,899,0,679,680,681,682,683,684,685,686,687,688,689,690,0,0,691,692,693,694,695,696,697,698,699,700,701,702,703,704,0,0,705,706,0,0,0,900,0,0,0,0,0,0,0,0,0,0,901,902];
static CPU_HCS08:Tables=Tables{ pages:&[(0,&PAGE_HCS08_00),(158,&PAGE_HCS08_9E)],sizes:&SIZE_M6808 };
static ENTRIES: &[Entry]=&[
    Entry(Id::ILLGL,[Handler::Illgl,Handler::Inh]),
    Entry(Id::NOP,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSRD,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASLD,[Handler::Inh,Handler::Inh]),
    Entry(Id::TAP,[Handler::Inh,Handler::Inh]),
    Entry(Id::TPA,[Handler::Inh,Handler::Inh]),
    Entry(Id::INX,[Handler::Inh,Handler::Inh]),
    Entry(Id::DEX,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLV,[Handler::Inh,Handler::Inh]),
    Entry(Id::SEV,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLC,[Handler::Inh,Handler::Inh]),
    Entry(Id::SEC,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLI,[Handler::Inh,Handler::Inh]),
    Entry(Id::SEI,[Handler::Inh,Handler::Inh]),
    Entry(Id::SBA,[Handler::Inh,Handler::Inh]),
    Entry(Id::CBA,[Handler::Inh,Handler::Inh]),
    Entry(Id::TAB,[Handler::Inh,Handler::Inh]),
    Entry(Id::TBA,[Handler::Inh,Handler::Inh]),
    Entry(Id::XGDX,[Handler::Inh,Handler::Inh]),
    Entry(Id::DAA,[Handler::Inh,Handler::Inh]),
    Entry(Id::SLP,[Handler::Inh,Handler::Inh]),
    Entry(Id::ABA,[Handler::Inh,Handler::Inh]),
    Entry(Id::BRA,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BRN,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BHI,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BLS,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BCC,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BCS,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BNE,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BEQ,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BVC,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BVS,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BPL,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BMI,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BGE,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BLT,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BGT,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BLE,[Handler::Rel8,Handler::Inh]),
    Entry(Id::TSX,[Handler::Inh,Handler::Inh]),
    Entry(Id::INS,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULA,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULB,[Handler::Inh,Handler::Inh]),
    Entry(Id::DES,[Handler::Inh,Handler::Inh]),
    Entry(Id::TXS,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHA,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHB,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULX,[Handler::Inh,Handler::Inh]),
    Entry(Id::RTS,[Handler::Inh,Handler::Inh]),
    Entry(Id::ABX,[Handler::Inh,Handler::Inh]),
    Entry(Id::RTI,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHX,[Handler::Inh,Handler::Inh]),
    Entry(Id::MUL,[Handler::Inh,Handler::Inh]),
    Entry(Id::WAI,[Handler::Inh,Handler::Inh]),
    Entry(Id::SWI,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEGA,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMA,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSRA,[Handler::Inh,Handler::Inh]),
    Entry(Id::RORA,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASRA,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASLA,[Handler::Inh,Handler::Inh]),
    Entry(Id::ROLA,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECA,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCA,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTA,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRA,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEGB,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMB,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSRB,[Handler::Inh,Handler::Inh]),
    Entry(Id::RORB,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASRB,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASLB,[Handler::Inh,Handler::Inh]),
    Entry(Id::ROLB,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECB,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCB,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTB,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRB,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEG,[Handler::IdxX,Handler::Inh]),
    Entry(Id::AIM,[Handler::Imm8,Handler::IdxX]),
    Entry(Id::OIM,[Handler::Imm8,Handler::IdxX]),
    Entry(Id::COM,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LSR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::EIM,[Handler::Imm8,Handler::IdxX]),
    Entry(Id::ROR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ASR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ASL,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ROL,[Handler::IdxX,Handler::Inh]),
    Entry(Id::DEC,[Handler::IdxX,Handler::Inh]),
    Entry(Id::TIM,[Handler::Imm8,Handler::IdxX]),
    Entry(Id::INC,[Handler::IdxX,Handler::Inh]),
    Entry(Id::TST,[Handler::IdxX,Handler::Inh]),
    Entry(Id::JMP,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CLR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::NEG,[Handler::Ext,Handler::Inh]),
    Entry(Id::AIM,[Handler::Imm8,Handler::Dir]),
    Entry(Id::OIM,[Handler::Imm8,Handler::Dir]),
    Entry(Id::COM,[Handler::Ext,Handler::Inh]),
    Entry(Id::LSR,[Handler::Ext,Handler::Inh]),
    Entry(Id::EIM,[Handler::Imm8,Handler::Dir]),
    Entry(Id::ROR,[Handler::Ext,Handler::Inh]),
    Entry(Id::ASR,[Handler::Ext,Handler::Inh]),
    Entry(Id::ASL,[Handler::Ext,Handler::Inh]),
    Entry(Id::ROL,[Handler::Ext,Handler::Inh]),
    Entry(Id::DEC,[Handler::Ext,Handler::Inh]),
    Entry(Id::TIM,[Handler::Imm8,Handler::Dir]),
    Entry(Id::INC,[Handler::Ext,Handler::Inh]),
    Entry(Id::TST,[Handler::Ext,Handler::Inh]),
    Entry(Id::JMP,[Handler::Ext,Handler::Inh]),
    Entry(Id::CLR,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SBCA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SUBD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ANDA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::BITA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDAA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::EORA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADCA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ORAA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADDA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CPX,[Handler::Imm16,Handler::Inh]),
    Entry(Id::BSR,[Handler::Rel8,Handler::Inh]),
    Entry(Id::LDS,[Handler::Imm16,Handler::Inh]),
    Entry(Id::SUBA,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPA,[Handler::Dir,Handler::Inh]),
    Entry(Id::SBCA,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ANDA,[Handler::Dir,Handler::Inh]),
    Entry(Id::BITA,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDAA,[Handler::Dir,Handler::Inh]),
    Entry(Id::STAA,[Handler::Dir,Handler::Inh]),
    Entry(Id::EORA,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADCA,[Handler::Dir,Handler::Inh]),
    Entry(Id::ORAA,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDA,[Handler::Dir,Handler::Inh]),
    Entry(Id::CPX,[Handler::Dir,Handler::Inh]),
    Entry(Id::JSR,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDS,[Handler::Dir,Handler::Inh]),
    Entry(Id::STS,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CMPA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SBCA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SUBD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ANDA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::BITA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDAA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STAA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::EORA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADCA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ORAA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADDA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxX,Handler::Inh]),
    Entry(Id::JSR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDS,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STS,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SUBA,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPA,[Handler::Ext,Handler::Inh]),
    Entry(Id::SBCA,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ANDA,[Handler::Ext,Handler::Inh]),
    Entry(Id::BITA,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDAA,[Handler::Ext,Handler::Inh]),
    Entry(Id::STAA,[Handler::Ext,Handler::Inh]),
    Entry(Id::EORA,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADCA,[Handler::Ext,Handler::Inh]),
    Entry(Id::ORAA,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDA,[Handler::Ext,Handler::Inh]),
    Entry(Id::CPX,[Handler::Ext,Handler::Inh]),
    Entry(Id::JSR,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDS,[Handler::Ext,Handler::Inh]),
    Entry(Id::STS,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SBCB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADDD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ANDB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::BITB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDAB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::EORB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADCB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ORAB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADDB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDX,[Handler::Imm16,Handler::Inh]),
    Entry(Id::SUBB,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPB,[Handler::Dir,Handler::Inh]),
    Entry(Id::SBCB,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ANDB,[Handler::Dir,Handler::Inh]),
    Entry(Id::BITB,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDAB,[Handler::Dir,Handler::Inh]),
    Entry(Id::STAB,[Handler::Dir,Handler::Inh]),
    Entry(Id::EORB,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADCB,[Handler::Dir,Handler::Inh]),
    Entry(Id::ORAB,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDB,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDD,[Handler::Dir,Handler::Inh]),
    Entry(Id::STD,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDX,[Handler::Dir,Handler::Inh]),
    Entry(Id::STX,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CMPB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SBCB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADDD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ANDB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::BITB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDAB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STAB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::EORB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADCB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ORAB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADDB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SUBB,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPB,[Handler::Ext,Handler::Inh]),
    Entry(Id::SBCB,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ANDB,[Handler::Ext,Handler::Inh]),
    Entry(Id::BITB,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDAB,[Handler::Ext,Handler::Inh]),
    Entry(Id::STAB,[Handler::Ext,Handler::Inh]),
    Entry(Id::EORB,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADCB,[Handler::Ext,Handler::Inh]),
    Entry(Id::ORAB,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDB,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDD,[Handler::Ext,Handler::Inh]),
    Entry(Id::STD,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDX,[Handler::Ext,Handler::Inh]),
    Entry(Id::STX,[Handler::Ext,Handler::Inh]),
    Entry(Id::NEG,[Handler::Dir,Handler::Inh]),
    Entry(Id::COM,[Handler::Dir,Handler::Inh]),
    Entry(Id::LSR,[Handler::Dir,Handler::Inh]),
    Entry(Id::ROR,[Handler::Dir,Handler::Inh]),
    Entry(Id::ASR,[Handler::Dir,Handler::Inh]),
    Entry(Id::LSL,[Handler::Dir,Handler::Inh]),
    Entry(Id::ROL,[Handler::Dir,Handler::Inh]),
    Entry(Id::DEC,[Handler::Dir,Handler::Inh]),
    Entry(Id::INC,[Handler::Dir,Handler::Inh]),
    Entry(Id::TST,[Handler::Dir,Handler::Inh]),
    Entry(Id::JMP,[Handler::Dir,Handler::Inh]),
    Entry(Id::CLR,[Handler::Dir,Handler::Inh]),
    Entry(Id::SYNC,[Handler::Inh,Handler::Inh]),
    Entry(Id::SEXW,[Handler::Inh,Handler::Inh]),
    Entry(Id::LBRA,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBSR,[Handler::Rel16,Handler::Inh]),
    Entry(Id::ORCC,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ANDCC,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SEX,[Handler::Inh,Handler::Inh]),
    Entry(Id::EXG,[Handler::Rr09,Handler::Inh]),
    Entry(Id::TFR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::LEAX,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LEAY,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LEAS,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LEAU,[Handler::Idx09,Handler::Inh]),
    Entry(Id::PSHS,[Handler::Rbits,Handler::Inh]),
    Entry(Id::PULS,[Handler::Rbits,Handler::Inh]),
    Entry(Id::PSHU,[Handler::Rbits,Handler::Inh]),
    Entry(Id::PULU,[Handler::Rbits,Handler::Inh]),
    Entry(Id::CWAI,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LSLA,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSLB,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEG,[Handler::Idx09,Handler::Inh]),
    Entry(Id::OIM,[Handler::Imm8,Handler::Idx09]),
    Entry(Id::AIM,[Handler::Imm8,Handler::Idx09]),
    Entry(Id::COM,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LSR,[Handler::Idx09,Handler::Inh]),
    Entry(Id::EIM,[Handler::Imm8,Handler::Idx09]),
    Entry(Id::ROR,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ASR,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LSL,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ROL,[Handler::Idx09,Handler::Inh]),
    Entry(Id::DEC,[Handler::Idx09,Handler::Inh]),
    Entry(Id::TIM,[Handler::Imm8,Handler::Idx09]),
    Entry(Id::INC,[Handler::Idx09,Handler::Inh]),
    Entry(Id::TST,[Handler::Idx09,Handler::Inh]),
    Entry(Id::JMP,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CLR,[Handler::Idx09,Handler::Inh]),
    Entry(Id::OIM,[Handler::Imm8,Handler::Ext]),
    Entry(Id::AIM,[Handler::Imm8,Handler::Ext]),
    Entry(Id::EIM,[Handler::Imm8,Handler::Ext]),
    Entry(Id::LSL,[Handler::Ext,Handler::Inh]),
    Entry(Id::TIM,[Handler::Imm8,Handler::Ext]),
    Entry(Id::LDA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ORA,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPX,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDA,[Handler::Dir,Handler::Inh]),
    Entry(Id::STA,[Handler::Dir,Handler::Inh]),
    Entry(Id::ORA,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPX,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SBCA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SUBD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ANDA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::BITA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::EORA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADCA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ORA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDA,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPX,[Handler::Idx09,Handler::Inh]),
    Entry(Id::JSR,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDX,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STX,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDA,[Handler::Ext,Handler::Inh]),
    Entry(Id::STA,[Handler::Ext,Handler::Inh]),
    Entry(Id::ORA,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPX,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ORB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDQ,[Handler::Imm32,Handler::Inh]),
    Entry(Id::LDU,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDB,[Handler::Dir,Handler::Inh]),
    Entry(Id::STB,[Handler::Dir,Handler::Inh]),
    Entry(Id::ORB,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDU,[Handler::Dir,Handler::Inh]),
    Entry(Id::STU,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SBCB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ANDB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::BITB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::EORB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADCB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ORB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDB,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDU,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STU,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDB,[Handler::Ext,Handler::Inh]),
    Entry(Id::STB,[Handler::Ext,Handler::Inh]),
    Entry(Id::ORB,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDU,[Handler::Ext,Handler::Inh]),
    Entry(Id::STU,[Handler::Ext,Handler::Inh]),
    Entry(Id::LBRN,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBHI,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBLS,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBCC,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBCS,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBNE,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBEQ,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBVC,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBVS,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBPL,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBMI,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBGE,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBLT,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBGT,[Handler::Rel16,Handler::Inh]),
    Entry(Id::LBLE,[Handler::Rel16,Handler::Inh]),
    Entry(Id::ADDR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::ADCR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::SUBR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::SBCR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::ANDR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::ORR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::EORR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::CMPR,[Handler::Rr09,Handler::Inh]),
    Entry(Id::PSHSW,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULSW,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHUW,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULUW,[Handler::Inh,Handler::Inh]),
    Entry(Id::SWI2,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEGD,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMD,[Handler::Inh,Handler::Inh]),
    Entry(Id::RORD,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASRD,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSLD,[Handler::Inh,Handler::Inh]),
    Entry(Id::ROLD,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECD,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCD,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTD,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRD,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMW,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSRW,[Handler::Inh,Handler::Inh]),
    Entry(Id::RORW,[Handler::Inh,Handler::Inh]),
    Entry(Id::ROLW,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECW,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCW,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTW,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRW,[Handler::Inh,Handler::Inh]),
    Entry(Id::SUBW,[Handler::Imm16,Handler::Inh]),
    Entry(Id::CMPW,[Handler::Imm16,Handler::Inh]),
    Entry(Id::SBCD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::CMPD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ANDD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::BITD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDW,[Handler::Imm16,Handler::Inh]),
    Entry(Id::EORD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ADCD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ORD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::ADDW,[Handler::Imm16,Handler::Inh]),
    Entry(Id::CMPY,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDY,[Handler::Imm16,Handler::Inh]),
    Entry(Id::SUBW,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPW,[Handler::Dir,Handler::Inh]),
    Entry(Id::SBCD,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ANDD,[Handler::Dir,Handler::Inh]),
    Entry(Id::BITD,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDW,[Handler::Dir,Handler::Inh]),
    Entry(Id::STW,[Handler::Dir,Handler::Inh]),
    Entry(Id::EORD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADCD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ORD,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDW,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPY,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDY,[Handler::Dir,Handler::Inh]),
    Entry(Id::STY,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBW,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPW,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SBCD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ANDD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::BITD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDW,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STW,[Handler::Idx09,Handler::Inh]),
    Entry(Id::EORD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADCD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ORD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDW,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPY,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDY,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STY,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SUBW,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPW,[Handler::Ext,Handler::Inh]),
    Entry(Id::SBCD,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ANDD,[Handler::Ext,Handler::Inh]),
    Entry(Id::BITD,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDW,[Handler::Ext,Handler::Inh]),
    Entry(Id::STW,[Handler::Ext,Handler::Inh]),
    Entry(Id::EORD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADCD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ORD,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDW,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPY,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDY,[Handler::Ext,Handler::Inh]),
    Entry(Id::STY,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDQ,[Handler::Dir,Handler::Inh]),
    Entry(Id::STQ,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDQ,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STQ,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDS,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STS,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDQ,[Handler::Ext,Handler::Inh]),
    Entry(Id::STQ,[Handler::Ext,Handler::Inh]),
    Entry(Id::BAND,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::BIAND,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::BOR,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::BIOR,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::BEOR,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::BIEOR,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::LDBT,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::STBT,[Handler::Bitmv,Handler::Inh]),
    Entry(Id::TFM,[Handler::Tfm,Handler::Inh]),
    Entry(Id::BITMD,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDMD,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SWI3,[Handler::Inh,Handler::Inh]),
    Entry(Id::COME,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECE,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCE,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTE,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRE,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMF,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECF,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCF,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTF,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRF,[Handler::Inh,Handler::Inh]),
    Entry(Id::SUBE,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPE,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPU,[Handler::Imm16,Handler::Inh]),
    Entry(Id::LDE,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADDE,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPS,[Handler::Imm16,Handler::Inh]),
    Entry(Id::DIVD,[Handler::Imm8,Handler::Inh]),
    Entry(Id::DIVQ,[Handler::Imm16,Handler::Inh]),
    Entry(Id::MULD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::SUBE,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPE,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPU,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDE,[Handler::Dir,Handler::Inh]),
    Entry(Id::STE,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDE,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPS,[Handler::Dir,Handler::Inh]),
    Entry(Id::DIVD,[Handler::Dir,Handler::Inh]),
    Entry(Id::DIVQ,[Handler::Dir,Handler::Inh]),
    Entry(Id::MULD,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBE,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPE,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPU,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDE,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STE,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDE,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPS,[Handler::Idx09,Handler::Inh]),
    Entry(Id::DIVD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::DIVQ,[Handler::Idx09,Handler::Inh]),
    Entry(Id::MULD,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SUBE,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPE,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPU,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDE,[Handler::Ext,Handler::Inh]),
    Entry(Id::STE,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDE,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPS,[Handler::Ext,Handler::Inh]),
    Entry(Id::DIVD,[Handler::Ext,Handler::Inh]),
    Entry(Id::DIVQ,[Handler::Ext,Handler::Inh]),
    Entry(Id::MULD,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBF,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMPF,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDF,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADDF,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SUBF,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMPF,[Handler::Dir,Handler::Inh]),
    Entry(Id::LDF,[Handler::Dir,Handler::Inh]),
    Entry(Id::STF,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADDF,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBF,[Handler::Idx09,Handler::Inh]),
    Entry(Id::CMPF,[Handler::Idx09,Handler::Inh]),
    Entry(Id::LDF,[Handler::Idx09,Handler::Inh]),
    Entry(Id::STF,[Handler::Idx09,Handler::Inh]),
    Entry(Id::ADDF,[Handler::Idx09,Handler::Inh]),
    Entry(Id::SUBF,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMPF,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDF,[Handler::Ext,Handler::Inh]),
    Entry(Id::STF,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADDF,[Handler::Ext,Handler::Inh]),
    Entry(Id::BRSET,[Handler::Opidxdr,Handler::Inh]),
    Entry(Id::BRCLR,[Handler::Opidxdr,Handler::Inh]),
    Entry(Id::BCLR,[Handler::Opidx,Handler::Dir]),
    Entry(Id::BSET,[Handler::Opidx,Handler::Dir]),
    Entry(Id::BHCC,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BHCS,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BMC,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BMS,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BIL,[Handler::Rel8,Handler::Inh]),
    Entry(Id::BIH,[Handler::Rel8,Handler::Inh]),
    Entry(Id::NEGX,[Handler::Inh,Handler::Inh]),
    Entry(Id::COMX,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSRX,[Handler::Inh,Handler::Inh]),
    Entry(Id::RORX,[Handler::Inh,Handler::Inh]),
    Entry(Id::ASRX,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSLX,[Handler::Inh,Handler::Inh]),
    Entry(Id::ROLX,[Handler::Inh,Handler::Inh]),
    Entry(Id::DECX,[Handler::Inh,Handler::Inh]),
    Entry(Id::INCX,[Handler::Inh,Handler::Inh]),
    Entry(Id::TSTX,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRX,[Handler::Inh,Handler::Inh]),
    Entry(Id::LSL,[Handler::IdxX,Handler::Inh]),
    Entry(Id::NEG,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::COM,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::LSR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ROR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ASR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::LSL,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ROL,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::DEC,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::INC,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::TST,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::CLR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::STOP,[Handler::Inh,Handler::Inh]),
    Entry(Id::WAIT,[Handler::Inh,Handler::Inh]),
    Entry(Id::TAX,[Handler::Inh,Handler::Inh]),
    Entry(Id::RSP,[Handler::Inh,Handler::Inh]),
    Entry(Id::TXA,[Handler::Inh,Handler::Inh]),
    Entry(Id::SUB,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CMP,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SBC,[Handler::Imm8,Handler::Inh]),
    Entry(Id::CPX,[Handler::Imm8,Handler::Inh]),
    Entry(Id::AND,[Handler::Imm8,Handler::Inh]),
    Entry(Id::BIT,[Handler::Imm8,Handler::Inh]),
    Entry(Id::EOR,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADC,[Handler::Imm8,Handler::Inh]),
    Entry(Id::ADD,[Handler::Imm8,Handler::Inh]),
    Entry(Id::LDX,[Handler::Imm8,Handler::Inh]),
    Entry(Id::SUB,[Handler::Dir,Handler::Inh]),
    Entry(Id::CMP,[Handler::Dir,Handler::Inh]),
    Entry(Id::SBC,[Handler::Dir,Handler::Inh]),
    Entry(Id::AND,[Handler::Dir,Handler::Inh]),
    Entry(Id::BIT,[Handler::Dir,Handler::Inh]),
    Entry(Id::EOR,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADC,[Handler::Dir,Handler::Inh]),
    Entry(Id::ADD,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUB,[Handler::Ext,Handler::Inh]),
    Entry(Id::CMP,[Handler::Ext,Handler::Inh]),
    Entry(Id::SBC,[Handler::Ext,Handler::Inh]),
    Entry(Id::AND,[Handler::Ext,Handler::Inh]),
    Entry(Id::BIT,[Handler::Ext,Handler::Inh]),
    Entry(Id::EOR,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADC,[Handler::Ext,Handler::Inh]),
    Entry(Id::ADD,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUB,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::CMP,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::SBC,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::AND,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::BIT,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::LDA,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::STA,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::EOR,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::ADC,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::ORA,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::ADD,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::JMP,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::JSR,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::SUB,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CMP,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SBC,[Handler::IdxX,Handler::Inh]),
    Entry(Id::AND,[Handler::IdxX,Handler::Inh]),
    Entry(Id::BIT,[Handler::IdxX,Handler::Inh]),
    Entry(Id::LDA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::EOR,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADC,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ORA,[Handler::IdxX,Handler::Inh]),
    Entry(Id::ADD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::SUB,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::CMP,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::SBC,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::AND,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::BIT,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::LDA,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::STA,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::EOR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ADC,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ORA,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::ADD,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::JMP,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::JSR,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::CBEQ,[Handler::Dir,Handler::Rel8]),
    Entry(Id::STHX,[Handler::Dir,Handler::Inh]),
    Entry(Id::DBNZ,[Handler::Dir,Handler::Rel8]),
    Entry(Id::CBEQA,[Handler::Imm8rel,Handler::Inh]),
    Entry(Id::LDHX,[Handler::Imm16,Handler::Inh]),
    Entry(Id::DBNZA,[Handler::Rel8,Handler::Inh]),
    Entry(Id::MOV,[Handler::Dir,Handler::Dir]),
    Entry(Id::CBEQX,[Handler::Imm8rel,Handler::Inh]),
    Entry(Id::DIV,[Handler::Inh,Handler::Inh]),
    Entry(Id::LDHX,[Handler::Dir,Handler::Inh]),
    Entry(Id::DBNZX,[Handler::Rel8,Handler::Inh]),
    Entry(Id::MOV,[Handler::Dir,Handler::IdxX0p]),
    Entry(Id::CBEQ,[Handler::IdxXp,Handler::Rel8]),
    Entry(Id::NSA,[Handler::Inh,Handler::Inh]),
    Entry(Id::CPHX,[Handler::Imm16,Handler::Inh]),
    Entry(Id::DBNZ,[Handler::IdxX,Handler::Rel8]),
    Entry(Id::MOV,[Handler::Imm8,Handler::Dir]),
    Entry(Id::CBEQ,[Handler::IdxX0p,Handler::Rel8]),
    Entry(Id::CPHX,[Handler::Dir,Handler::Inh]),
    Entry(Id::DBNZ,[Handler::IdxX0,Handler::Rel8]),
    Entry(Id::MOV,[Handler::IdxX0p,Handler::Dir]),
    Entry(Id::PULH,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHH,[Handler::Inh,Handler::Inh]),
    Entry(Id::CLRH,[Handler::Inh,Handler::Inh]),
    Entry(Id::AIS,[Handler::Imm8,Handler::Inh]),
    Entry(Id::AIX,[Handler::Imm8,Handler::Inh]),
    Entry(Id::NEG,[Handler::IdxS,Handler::Inh]),
    Entry(Id::CBEQ,[Handler::IdxS,Handler::Rel8]),
    Entry(Id::COM,[Handler::IdxS,Handler::Inh]),
    Entry(Id::LSR,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ROR,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ASR,[Handler::IdxS,Handler::Inh]),
    Entry(Id::LSL,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ROL,[Handler::IdxS,Handler::Inh]),
    Entry(Id::DEC,[Handler::IdxS,Handler::Inh]),
    Entry(Id::DBNZ,[Handler::IdxS,Handler::Rel8]),
    Entry(Id::INC,[Handler::IdxS,Handler::Inh]),
    Entry(Id::TST,[Handler::IdxS,Handler::Inh]),
    Entry(Id::CLR,[Handler::IdxS,Handler::Inh]),
    Entry(Id::SUB,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::CMP,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::SBC,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::AND,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::BIT,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::LDA,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::STA,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::EOR,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::ADC,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::ORA,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::ADD,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxS16,Handler::Inh]),
    Entry(Id::SUB,[Handler::IdxS,Handler::Inh]),
    Entry(Id::CMP,[Handler::IdxS,Handler::Inh]),
    Entry(Id::SBC,[Handler::IdxS,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxS,Handler::Inh]),
    Entry(Id::AND,[Handler::IdxS,Handler::Inh]),
    Entry(Id::BIT,[Handler::IdxS,Handler::Inh]),
    Entry(Id::LDA,[Handler::IdxS,Handler::Inh]),
    Entry(Id::STA,[Handler::IdxS,Handler::Inh]),
    Entry(Id::EOR,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ADC,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ORA,[Handler::IdxS,Handler::Inh]),
    Entry(Id::ADD,[Handler::IdxS,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxS,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxS,Handler::Inh]),
    Entry(Id::TEST,[Handler::Inh,Handler::Inh]),
    Entry(Id::IDIV,[Handler::Inh,Handler::Inh]),
    Entry(Id::FDIV,[Handler::Inh,Handler::Inh]),
    Entry(Id::BRSET,[Handler::Dir,Handler::Imm8rel]),
    Entry(Id::BRCLR,[Handler::Dir,Handler::Imm8rel]),
    Entry(Id::BSET,[Handler::Dir,Handler::Imm8]),
    Entry(Id::BCLR,[Handler::Dir,Handler::Imm8]),
    Entry(Id::BSET,[Handler::IdxX,Handler::Imm8]),
    Entry(Id::BCLR,[Handler::IdxX,Handler::Imm8]),
    Entry(Id::BRSET,[Handler::IdxX,Handler::Imm8rel]),
    Entry(Id::BRCLR,[Handler::IdxX,Handler::Imm8rel]),
    Entry(Id::INY,[Handler::Inh,Handler::Inh]),
    Entry(Id::DEY,[Handler::Inh,Handler::Inh]),
    Entry(Id::BSET,[Handler::IdxY,Handler::Imm8]),
    Entry(Id::BCLR,[Handler::IdxY,Handler::Imm8]),
    Entry(Id::BRSET,[Handler::IdxY,Handler::Imm8rel]),
    Entry(Id::BRCLR,[Handler::IdxY,Handler::Imm8rel]),
    Entry(Id::TSY,[Handler::Inh,Handler::Inh]),
    Entry(Id::TYS,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULY,[Handler::Inh,Handler::Inh]),
    Entry(Id::ABY,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHY,[Handler::Inh,Handler::Inh]),
    Entry(Id::NEG,[Handler::IdxY,Handler::Inh]),
    Entry(Id::COM,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LSR,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ROR,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ASR,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ASL,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ROL,[Handler::IdxY,Handler::Inh]),
    Entry(Id::DEC,[Handler::IdxY,Handler::Inh]),
    Entry(Id::INC,[Handler::IdxY,Handler::Inh]),
    Entry(Id::TST,[Handler::IdxY,Handler::Inh]),
    Entry(Id::JMP,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CLR,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CPY,[Handler::Imm16,Handler::Inh]),
    Entry(Id::XGDY,[Handler::Inh,Handler::Inh]),
    Entry(Id::CPY,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CMPA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::SBCA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::SUBD,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ANDA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::BITA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDAA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STAA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::EORA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ADCA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ORAA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ADDA,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CPY,[Handler::IdxY,Handler::Inh]),
    Entry(Id::JSR,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDS,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STS,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CPY,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CMPB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::SBCB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ADDD,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ANDB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::BITB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDAB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STAB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::EORB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ADCB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ORAB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::ADDB,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDD,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STD,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDY,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STY,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CPD,[Handler::Imm16,Handler::Inh]),
    Entry(Id::CPD,[Handler::Dir,Handler::Inh]),
    Entry(Id::CPD,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CPY,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CPD,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDY,[Handler::IdxX,Handler::Inh]),
    Entry(Id::STY,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CPD,[Handler::IdxY,Handler::Inh]),
    Entry(Id::CPX,[Handler::IdxY,Handler::Inh]),
    Entry(Id::LDX,[Handler::IdxY,Handler::Inh]),
    Entry(Id::STX,[Handler::IdxY,Handler::Inh]),
    Entry(Id::BGND,[Handler::Inh,Handler::Inh]),
    Entry(Id::MEM,[Handler::Inh,Handler::Inh]),
    Entry(Id::DBEQ,[Handler::Loop,Handler::Inh]),
    Entry(Id::JMP,[Handler::Idx12,Handler::Inh]),
    Entry(Id::RTC,[Handler::Inh,Handler::Inh]),
    Entry(Id::BSET,[Handler::Idx12,Handler::Imm8]),
    Entry(Id::BCLR,[Handler::Idx12,Handler::Imm8]),
    Entry(Id::BRSET,[Handler::Idx12,Handler::Imm8rel]),
    Entry(Id::BRCLR,[Handler::Idx12,Handler::Imm8rel]),
    Entry(Id::EDIV,[Handler::Inh,Handler::Inh]),
    Entry(Id::EMUL,[Handler::Inh,Handler::Inh]),
    Entry(Id::JSR,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LEAY,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LEAX,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LEAS,[Handler::Idx12,Handler::Inh]),
    Entry(Id::BSET,[Handler::Ext,Handler::Imm8]),
    Entry(Id::BCLR,[Handler::Ext,Handler::Imm8]),
    Entry(Id::BRSET,[Handler::Ext,Handler::Imm8rel]),
    Entry(Id::BRCLR,[Handler::Ext,Handler::Imm8rel]),
    Entry(Id::PULC,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHC,[Handler::Inh,Handler::Inh]),
    Entry(Id::PULD,[Handler::Inh,Handler::Inh]),
    Entry(Id::PSHD,[Handler::Inh,Handler::Inh]),
    Entry(Id::WAVR,[Handler::Inh,Handler::Inh]),
    Entry(Id::CALL,[Handler::Ext,Handler::Index]),
    Entry(Id::CALL,[Handler::Idx12,Handler::Index]),
    Entry(Id::NEG,[Handler::Idx12,Handler::Inh]),
    Entry(Id::COM,[Handler::Idx12,Handler::Inh]),
    Entry(Id::INC,[Handler::Idx12,Handler::Inh]),
    Entry(Id::DEC,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LSR,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ROL,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ROR,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ASR,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ASL,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CLR,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STAA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STAB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STY,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STX,[Handler::Idx12,Handler::Inh]),
    Entry(Id::STS,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CPS,[Handler::Imm16,Handler::Inh]),
    Entry(Id::CPS,[Handler::Dir,Handler::Inh]),
    Entry(Id::SUBA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CMPA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::SBCA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::SUBD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ANDA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::BITA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDAA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EORA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ADCA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ORAA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ADDA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CPD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CPY,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CPX,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CPS,[Handler::Idx12,Handler::Inh]),
    Entry(Id::TFR,[Handler::Rr12,Handler::Inh]),
    Entry(Id::CPS,[Handler::Ext,Handler::Inh]),
    Entry(Id::SUBB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::CMPB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::SBCB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ADDD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ANDB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::BITB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDAB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::TST,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EORB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ADCB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ORAB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::ADDB,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDY,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDX,[Handler::Idx12,Handler::Inh]),
    Entry(Id::LDS,[Handler::Idx12,Handler::Inh]),
    Entry(Id::MOVW,[Handler::Imm16i12x,Handler::Inh]),
    Entry(Id::MOVW,[Handler::Exti12x,Handler::Inh]),
    Entry(Id::MOVW,[Handler::Idx12,Handler::Idx12]),
    Entry(Id::MOVW,[Handler::Imm16,Handler::Ext]),
    Entry(Id::MOVW,[Handler::Ext,Handler::Ext]),
    Entry(Id::MOVW,[Handler::Idx12,Handler::Ext]),
    Entry(Id::MOVB,[Handler::Imm8i12x,Handler::Inh]),
    Entry(Id::MOVB,[Handler::Exti12x,Handler::Inh]),
    Entry(Id::MOVB,[Handler::Idx12,Handler::Idx12]),
    Entry(Id::MOVB,[Handler::Imm8,Handler::Ext]),
    Entry(Id::MOVB,[Handler::Ext,Handler::Ext]),
    Entry(Id::MOVB,[Handler::Idx12,Handler::Ext]),
    Entry(Id::EMACS,[Handler::Ext,Handler::Inh]),
    Entry(Id::EMULS,[Handler::Inh,Handler::Inh]),
    Entry(Id::EDIVS,[Handler::Inh,Handler::Inh]),
    Entry(Id::IDIVS,[Handler::Inh,Handler::Inh]),
    Entry(Id::MAXA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::MINA,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EMAXD,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EMIND,[Handler::Idx12,Handler::Inh]),
    Entry(Id::MAXM,[Handler::Idx12,Handler::Inh]),
    Entry(Id::MINM,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EMAXM,[Handler::Idx12,Handler::Inh]),
    Entry(Id::EMINM,[Handler::Idx12,Handler::Inh]),
    Entry(Id::REV,[Handler::Inh,Handler::Inh]),
    Entry(Id::REVW,[Handler::Inh,Handler::Inh]),
    Entry(Id::WAV,[Handler::Inh,Handler::Inh]),
    Entry(Id::TBL,[Handler::Idx12s,Handler::Inh]),
    Entry(Id::ETBL,[Handler::Idx12s,Handler::Inh]),
    Entry(Id::LDHX,[Handler::Ext,Handler::Inh]),
    Entry(Id::CPHX,[Handler::Ext,Handler::Inh]),
    Entry(Id::STHX,[Handler::Ext,Handler::Inh]),
    Entry(Id::LDHX,[Handler::IdxX0,Handler::Inh]),
    Entry(Id::LDHX,[Handler::IdxX16,Handler::Inh]),
    Entry(Id::LDHX,[Handler::IdxX,Handler::Inh]),
    Entry(Id::CPHX,[Handler::IdxS,Handler::Inh]),
    Entry(Id::LDHX,[Handler::IdxS,Handler::Inh]),
    Entry(Id::STHX,[Handler::IdxS,Handler::Inh]),
];
