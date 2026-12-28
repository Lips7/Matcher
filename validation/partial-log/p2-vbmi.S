00000000003dedb0 <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>>:
  3dedb0:	55                   	push   rbp
  3dedb1:	48 89 e5             	mov    rbp,rsp
  3dedb4:	41 57                	push   r15
  3dedb6:	41 56                	push   r14
  3dedb8:	41 55                	push   r13
  3dedba:	41 54                	push   r12
  3dedbc:	53                   	push   rbx
  3dedbd:	48 83 e4 c0          	and    rsp,0xffffffffffffffc0
  3dedc1:	48 81 ec 40 01 00 00 	sub    rsp,0x140
  3dedc8:	4c 8b 76 08          	mov    r14,QWORD PTR [rsi+0x8]
  3dedcc:	48 8b 46 10          	mov    rax,QWORD PTR [rsi+0x10]
  3dedd0:	4c 8b 38             	mov    r15,QWORD PTR [rax]
  3dedd3:	4d 39 f7             	cmp    r15,r14
  3dedd6:	0f 87 ee 01 00 00    	ja     3defca <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x21a>
  3deddc:	48 89 fb             	mov    rbx,rdi
  3deddf:	4c 8b 26             	mov    r12,QWORD PTR [rsi]
  3dede2:	48 8b 46 18          	mov    rax,QWORD PTR [rsi+0x18]
  3dede6:	4c 8b 28             	mov    r13,QWORD PTR [rax]
  3dede9:	48 89 e7             	mov    rdi,rsp
  3dedec:	4c 89 ee             	mov    rsi,r13
  3dedef:	4c 89 e2             	mov    rdx,r12
  3dedf2:	e8 89 d7 08 00       	call   46c580 <core::core_arch::x86::avx512bw::_mm512_maskz_loadu_epi8>
  3dedf7:	4d 85 f6             	test   r14,r14
  3dedfa:	0f 84 df 01 00 00    	je     3defdf <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x22f>
  3dee00:	49 8d 56 ff          	lea    rdx,[r14-0x1]
  3dee04:	49 39 d7             	cmp    r15,rdx
  3dee07:	0f 87 c0 01 00 00    	ja     3defcd <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x21d>
  3dee0d:	0f 28 04 24          	movaps xmm0,XMMWORD PTR [rsp]
  3dee11:	0f 29 84 24 f0 00 00 	movaps XMMWORD PTR [rsp+0xf0],xmm0
  3dee18:	00 
  3dee19:	0f 28 44 24 10       	movaps xmm0,XMMWORD PTR [rsp+0x10]
  3dee1e:	0f 29 84 24 e0 00 00 	movaps XMMWORD PTR [rsp+0xe0],xmm0
  3dee25:	00 
  3dee26:	0f 28 44 24 20       	movaps xmm0,XMMWORD PTR [rsp+0x20]
  3dee2b:	0f 29 84 24 d0 00 00 	movaps XMMWORD PTR [rsp+0xd0],xmm0
  3dee32:	00 
  3dee33:	0f 28 44 24 30       	movaps xmm0,XMMWORD PTR [rsp+0x30]
  3dee38:	0f 29 84 24 c0 00 00 	movaps XMMWORD PTR [rsp+0xc0],xmm0
  3dee3f:	00 
  3dee40:	49 8d 54 24 01       	lea    rdx,[r12+0x1]
  3dee45:	48 89 e7             	mov    rdi,rsp
  3dee48:	4c 89 ee             	mov    rsi,r13
  3dee4b:	e8 30 d7 08 00       	call   46c580 <core::core_arch::x86::avx512bw::_mm512_maskz_loadu_epi8>
  3dee50:	49 83 fe 01          	cmp    r14,0x1
  3dee54:	0f 84 9d 01 00 00    	je     3deff7 <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x247>
  3dee5a:	49 8d 56 fe          	lea    rdx,[r14-0x2]
  3dee5e:	49 39 d7             	cmp    r15,rdx
  3dee61:	0f 87 66 01 00 00    	ja     3defcd <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x21d>
  3dee67:	0f 28 04 24          	movaps xmm0,XMMWORD PTR [rsp]
  3dee6b:	0f 29 84 24 b0 00 00 	movaps XMMWORD PTR [rsp+0xb0],xmm0
  3dee72:	00 
  3dee73:	0f 28 44 24 10       	movaps xmm0,XMMWORD PTR [rsp+0x10]
  3dee78:	0f 29 84 24 a0 00 00 	movaps XMMWORD PTR [rsp+0xa0],xmm0
  3dee7f:	00 
  3dee80:	0f 28 44 24 20       	movaps xmm0,XMMWORD PTR [rsp+0x20]
  3dee85:	0f 29 84 24 90 00 00 	movaps XMMWORD PTR [rsp+0x90],xmm0
  3dee8c:	00 
  3dee8d:	0f 28 44 24 30       	movaps xmm0,XMMWORD PTR [rsp+0x30]
  3dee92:	0f 29 84 24 80 00 00 	movaps XMMWORD PTR [rsp+0x80],xmm0
  3dee99:	00 
  3dee9a:	49 8d 54 24 02       	lea    rdx,[r12+0x2]
  3dee9f:	48 89 e7             	mov    rdi,rsp
  3deea2:	4c 89 ee             	mov    rsi,r13
  3deea5:	e8 d6 d6 08 00       	call   46c580 <core::core_arch::x86::avx512bw::_mm512_maskz_loadu_epi8>
  3deeaa:	49 83 fe 03          	cmp    r14,0x3
  3deeae:	0f 82 5b 01 00 00    	jb     3df00f <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x25f>
  3deeb4:	49 83 c6 fd          	add    r14,0xfffffffffffffffd
  3deeb8:	4c 89 f2             	mov    rdx,r14
  3deebb:	4d 39 f7             	cmp    r15,r14
  3deebe:	0f 87 09 01 00 00    	ja     3defcd <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>+0x21d>
  3deec4:	0f 28 04 24          	movaps xmm0,XMMWORD PTR [rsp]
  3deec8:	0f 29 44 24 70       	movaps XMMWORD PTR [rsp+0x70],xmm0
  3deecd:	0f 28 44 24 10       	movaps xmm0,XMMWORD PTR [rsp+0x10]
  3deed2:	0f 29 44 24 60       	movaps XMMWORD PTR [rsp+0x60],xmm0
  3deed7:	0f 28 44 24 20       	movaps xmm0,XMMWORD PTR [rsp+0x20]
  3deedc:	0f 29 44 24 50       	movaps XMMWORD PTR [rsp+0x50],xmm0
  3deee1:	0f 28 44 24 30       	movaps xmm0,XMMWORD PTR [rsp+0x30]
  3deee6:	0f 29 44 24 40       	movaps XMMWORD PTR [rsp+0x40],xmm0
  3deeeb:	49 83 c4 03          	add    r12,0x3
  3deeef:	48 89 e7             	mov    rdi,rsp
  3deef2:	4c 89 ee             	mov    rsi,r13
  3deef5:	4c 89 e2             	mov    rdx,r12
  3deef8:	e8 83 d6 08 00       	call   46c580 <core::core_arch::x86::avx512bw::_mm512_maskz_loadu_epi8>
  3deefd:	0f 28 04 24          	movaps xmm0,XMMWORD PTR [rsp]
  3def01:	0f 28 4c 24 10       	movaps xmm1,XMMWORD PTR [rsp+0x10]
  3def06:	0f 28 54 24 20       	movaps xmm2,XMMWORD PTR [rsp+0x20]
  3def0b:	0f 28 5c 24 30       	movaps xmm3,XMMWORD PTR [rsp+0x30]
  3def10:	0f 28 a4 24 c0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xc0]
  3def17:	00 
  3def18:	0f 29 63 30          	movaps XMMWORD PTR [rbx+0x30],xmm4
  3def1c:	0f 28 a4 24 d0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xd0]
  3def23:	00 
  3def24:	0f 29 63 20          	movaps XMMWORD PTR [rbx+0x20],xmm4
  3def28:	0f 28 a4 24 e0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xe0]
  3def2f:	00 
  3def30:	0f 29 63 10          	movaps XMMWORD PTR [rbx+0x10],xmm4
  3def34:	0f 28 a4 24 f0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xf0]
  3def3b:	00 
  3def3c:	0f 29 23             	movaps XMMWORD PTR [rbx],xmm4
  3def3f:	0f 28 a4 24 80 00 00 	movaps xmm4,XMMWORD PTR [rsp+0x80]
  3def46:	00 
  3def47:	0f 29 63 70          	movaps XMMWORD PTR [rbx+0x70],xmm4
  3def4b:	0f 28 a4 24 90 00 00 	movaps xmm4,XMMWORD PTR [rsp+0x90]
  3def52:	00 
  3def53:	0f 29 63 60          	movaps XMMWORD PTR [rbx+0x60],xmm4
  3def57:	0f 28 a4 24 a0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xa0]
  3def5e:	00 
  3def5f:	0f 29 63 50          	movaps XMMWORD PTR [rbx+0x50],xmm4
  3def63:	0f 28 a4 24 b0 00 00 	movaps xmm4,XMMWORD PTR [rsp+0xb0]
  3def6a:	00 
  3def6b:	0f 29 63 40          	movaps XMMWORD PTR [rbx+0x40],xmm4
  3def6f:	0f 28 64 24 40       	movaps xmm4,XMMWORD PTR [rsp+0x40]
  3def74:	0f 29 a3 b0 00 00 00 	movaps XMMWORD PTR [rbx+0xb0],xmm4
  3def7b:	0f 28 64 24 50       	movaps xmm4,XMMWORD PTR [rsp+0x50]
  3def80:	0f 29 a3 a0 00 00 00 	movaps XMMWORD PTR [rbx+0xa0],xmm4
  3def87:	0f 28 64 24 60       	movaps xmm4,XMMWORD PTR [rsp+0x60]
  3def8c:	0f 29 a3 90 00 00 00 	movaps XMMWORD PTR [rbx+0x90],xmm4
  3def93:	0f 28 64 24 70       	movaps xmm4,XMMWORD PTR [rsp+0x70]
  3def98:	0f 29 a3 80 00 00 00 	movaps XMMWORD PTR [rbx+0x80],xmm4
  3def9f:	0f 29 9b f0 00 00 00 	movaps XMMWORD PTR [rbx+0xf0],xmm3
  3defa6:	0f 29 93 e0 00 00 00 	movaps XMMWORD PTR [rbx+0xe0],xmm2
  3defad:	0f 29 8b d0 00 00 00 	movaps XMMWORD PTR [rbx+0xd0],xmm1
  3defb4:	0f 29 83 c0 00 00 00 	movaps XMMWORD PTR [rbx+0xc0],xmm0
  3defbb:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  3defbf:	5b                   	pop    rbx
  3defc0:	41 5c                	pop    r12
  3defc2:	41 5d                	pop    r13
  3defc4:	41 5e                	pop    r14
  3defc6:	41 5f                	pop    r15
  3defc8:	5d                   	pop    rbp
  3defc9:	c3                   	ret
  3defca:	4c 89 f2             	mov    rdx,r14
  3defcd:	48 8d 0d 94 17 11 00 	lea    rcx,[rip+0x111794]        # 4f0768 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1b18>
  3defd4:	31 ff                	xor    edi,edi
  3defd6:	4c 89 fe             	mov    rsi,r15
  3defd9:	ff 15 39 80 11 00    	call   QWORD PTR [rip+0x118039]        # 4f7018 <_DYNAMIC+0x280>
  3defdf:	bf 01 00 00 00       	mov    edi,0x1
  3defe4:	48 8d 0d 7d 17 11 00 	lea    rcx,[rip+0x11177d]        # 4f0768 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1b18>
  3defeb:	4c 89 f6             	mov    rsi,r14
  3defee:	4c 89 f2             	mov    rdx,r14
  3deff1:	ff 15 21 80 11 00    	call   QWORD PTR [rip+0x118021]        # 4f7018 <_DYNAMIC+0x280>
  3deff7:	bf 02 00 00 00       	mov    edi,0x2
  3deffc:	48 8d 0d 65 17 11 00 	lea    rcx,[rip+0x111765]        # 4f0768 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1b18>
  3df003:	4c 89 f6             	mov    rsi,r14
  3df006:	4c 89 f2             	mov    rdx,r14
  3df009:	ff 15 09 80 11 00    	call   QWORD PTR [rip+0x118009]        # 4f7018 <_DYNAMIC+0x280>
  3df00f:	bf 03 00 00 00       	mov    edi,0x3
  3df014:	48 8d 0d 4d 17 11 00 	lea    rcx,[rip+0x11174d]        # 4f0768 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1b18>
  3df01b:	4c 89 f6             	mov    rsi,r14
  3df01e:	4c 89 f2             	mov    rdx,r14
  3df021:	ff 15 f1 7f 11 00    	call   QWORD PTR [rip+0x117ff1]        # 4f7018 <_DYNAMIC+0x280>
  3df027:	cc                   	int3
  3df028:	cc                   	int3
  3df029:	cc                   	int3
  3df02a:	cc                   	int3
  3df02b:	cc                   	int3
  3df02c:	cc                   	int3
  3df02d:	cc                   	int3
  3df02e:	cc                   	int3
  3df02f:	cc                   	int3

00000000003e85a0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>>:
  3e85a0:	55                   	push   rbp
  3e85a1:	48 89 e5             	mov    rbp,rsp
  3e85a4:	41 57                	push   r15
  3e85a6:	41 56                	push   r14
  3e85a8:	41 55                	push   r13
  3e85aa:	41 54                	push   r12
  3e85ac:	53                   	push   rbx
  3e85ad:	48 83 e4 c0          	and    rsp,0xffffffffffffffc0
  3e85b1:	48 81 ec 00 03 00 00 	sub    rsp,0x300
  3e85b8:	4d 89 c5             	mov    r13,r8
  3e85bb:	49 89 f7             	mov    r15,rsi
  3e85be:	49 89 fc             	mov    r12,rdi
  3e85c1:	48 83 f9 43          	cmp    rcx,0x43
  3e85c5:	0f 83 7a 01 00 00    	jae    3e8745 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x1a5>
  3e85cb:	48 8d 59 fd          	lea    rbx,[rcx-0x3]
  3e85cf:	48 89 5c 24 58       	mov    QWORD PTR [rsp+0x58],rbx
  3e85d4:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e85db:	48 89 ce             	mov    rsi,rcx
  3e85de:	89 d9                	mov    ecx,ebx
  3e85e0:	48 d3 e0             	shl    rax,cl
  3e85e3:	48 f7 d0             	not    rax
  3e85e6:	48 89 44 24 38       	mov    QWORD PTR [rsp+0x38],rax
  3e85eb:	48 89 54 24 60       	mov    QWORD PTR [rsp+0x60],rdx
  3e85f0:	48 89 74 24 68       	mov    QWORD PTR [rsp+0x68],rsi
  3e85f5:	48 8d 44 24 58       	lea    rax,[rsp+0x58]
  3e85fa:	48 89 44 24 70       	mov    QWORD PTR [rsp+0x70],rax
  3e85ff:	48 8d 44 24 38       	lea    rax,[rsp+0x38]
  3e8604:	48 89 44 24 78       	mov    QWORD PTR [rsp+0x78],rax
  3e8609:	48 8d bc 24 c0 01 00 	lea    rdi,[rsp+0x1c0]
  3e8610:	00 
  3e8611:	48 8d 74 24 60       	lea    rsi,[rsp+0x60]
  3e8616:	e8 95 67 ff ff       	call   3dedb0 <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>>
  3e861b:	62 f1 fd 48 6f 44 24 	vmovdqa64 zmm0,ZMMWORD PTR [rsp+0x1c0]
  3e8622:	07 
  3e8623:	62 f1 fd 48 6f 4c 24 	vmovdqa64 zmm1,ZMMWORD PTR [rsp+0x200]
  3e862a:	08 
  3e862b:	62 f1 fd 48 6f 54 24 	vmovdqa64 zmm2,ZMMWORD PTR [rsp+0x240]
  3e8632:	09 
  3e8633:	62 f1 fd 48 6f 5c 24 	vmovdqa64 zmm3,ZMMWORD PTR [rsp+0x280]
  3e863a:	0a 
  3e863b:	62 f2 7d 48 79 25 fb 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2bcfb]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3b0>
  3e8642:	bc c2 ff 
  3e8645:	62 f2 75 48 04 ec    	vpmaddubsw zmm5,zmm1,zmm4
  3e864b:	62 f1 fd 48 6f 35 2b 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bd2b]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3f0>
  3e8652:	bd c2 ff 
  3e8655:	62 f1 75 48 d5 fe    	vpmullw zmm7,zmm1,zmm6
  3e865b:	62 71 fd 48 6f 05 5b 	vmovdqa64 zmm8,ZMMWORD PTR [rip+0xffffffffffc2bd5b]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x430>
  3e8662:	bd c2 ff 
  3e8665:	62 f2 3d 48 7d fd    	vpermt2b zmm7,zmm8,zmm5
  3e866b:	62 f1 45 48 fc e8    	vpaddb zmm5,zmm7,zmm0
  3e8671:	62 d2 55 48 8d 2f    	vpermb zmm5,zmm5,ZMMWORD PTR [r15]
  3e8677:	62 72 6d 48 04 cc    	vpmaddubsw zmm9,zmm2,zmm4
  3e867d:	62 71 6d 48 d5 d6    	vpmullw zmm10,zmm2,zmm6
  3e8683:	62 52 3d 48 7d d1    	vpermt2b zmm10,zmm8,zmm9
  3e8689:	62 f1 2d 48 fc c9    	vpaddb zmm1,zmm10,zmm1
  3e868f:	62 d2 75 48 8d 4f 01 	vpermb zmm1,zmm1,ZMMWORD PTR [r15+0x40]
  3e8696:	62 72 7d 48 04 cc    	vpmaddubsw zmm9,zmm0,zmm4
  3e869c:	62 f1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm6
  3e86a2:	62 d2 3d 48 7d c1    	vpermt2b zmm0,zmm8,zmm9
  3e86a8:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e86ae:	62 d2 7d 48 8d 47 02 	vpermb zmm0,zmm0,ZMMWORD PTR [r15+0x80]
  3e86b5:	62 f2 65 48 04 e4    	vpmaddubsw zmm4,zmm3,zmm4
  3e86bb:	62 f1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm6
  3e86c1:	62 f2 3d 48 7d f4    	vpermt2b zmm6,zmm8,zmm4
  3e86c7:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e86cd:	62 d2 6d 48 8d 57 03 	vpermb zmm2,zmm2,ZMMWORD PTR [r15+0xc0]
  3e86d4:	62 f3 f5 48 25 c5 80 	vpternlogq zmm0,zmm1,zmm5,0x80
  3e86db:	62 f1 65 48 fc cf    	vpaddb zmm1,zmm3,zmm7
  3e86e1:	62 d2 75 48 8d 4f 04 	vpermb zmm1,zmm1,ZMMWORD PTR [r15+0x100]
  3e86e8:	62 f3 fd 48 25 ca 80 	vpternlogq zmm1,zmm0,zmm2,0x80
  3e86ef:	c4 e1 f8 90 44 24 38 	kmovq  k0,QWORD PTR [rsp+0x38]
  3e86f6:	62 f2 75 48 26 c9    	vptestmb k1,zmm1,zmm1
  3e86fc:	c4 e1 f8 99 c1       	ktestq k0,k1
  3e8701:	74 30                	je     3e8733 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x193>
  3e8703:	c4 e1 fc 41 c1       	kandq  k0,k0,k1
  3e8708:	c4 61 fb 93 f0       	kmovq  r14,k0
  3e870d:	0f 1f 00             	nop    DWORD PTR [rax]
  3e8710:	f3 49 0f bc f6       	tzcnt  rsi,r14
  3e8715:	4c 89 ef             	mov    rdi,r13
  3e8718:	c5 f8 77             	vzeroupper
  3e871b:	e8 a0 8c 01 00       	call   4013c0 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>
  3e8720:	48 83 f8 02          	cmp    rax,0x2
  3e8724:	0f 85 5c 04 00 00    	jne    3e8b86 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5e6>
  3e872a:	49 8d 46 ff          	lea    rax,[r14-0x1]
  3e872e:	49 21 c6             	and    r14,rax
  3e8731:	75 dd                	jne    3e8710 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x170>
  3e8733:	49 89 5c 24 08       	mov    QWORD PTR [r12+0x8],rbx
  3e8738:	49 c7 04 24 02 00 00 	mov    QWORD PTR [r12],0x2
  3e873f:	00 
  3e8740:	e9 4a 04 00 00       	jmp    3e8b8f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5ef>
  3e8745:	48 89 54 24 20       	mov    QWORD PTR [rsp+0x20],rdx
  3e874a:	48 89 4c 24 10       	mov    QWORD PTR [rsp+0x10],rcx
  3e874f:	4c 89 64 24 08       	mov    QWORD PTR [rsp+0x8],r12
  3e8754:	62 d1 fe 48 6f 3f    	vmovdqu64 zmm7,ZMMWORD PTR [r15]
  3e875a:	62 51 fe 48 6f 5f 01 	vmovdqu64 zmm11,ZMMWORD PTR [r15+0x40]
  3e8761:	62 51 fe 48 6f 57 02 	vmovdqu64 zmm10,ZMMWORD PTR [r15+0x80]
  3e8768:	62 51 fe 48 6f 4f 03 	vmovdqu64 zmm9,ZMMWORD PTR [r15+0xc0]
  3e876f:	62 51 fe 48 6f 47 04 	vmovdqu64 zmm8,ZMMWORD PTR [r15+0x100]
  3e8776:	4d 8b 65 00          	mov    r12,QWORD PTR [r13+0x0]
  3e877a:	49 8b 45 08          	mov    rax,QWORD PTR [r13+0x8]
  3e877e:	48 89 44 24 50       	mov    QWORD PTR [rsp+0x50],rax
  3e8783:	49 8b 45 30          	mov    rax,QWORD PTR [r13+0x30]
  3e8787:	48 89 44 24 28       	mov    QWORD PTR [rsp+0x28],rax
  3e878c:	49 8b 45 28          	mov    rax,QWORD PTR [r13+0x28]
  3e8790:	48 89 44 24 48       	mov    QWORD PTR [rsp+0x48],rax
  3e8795:	49 8b 45 20          	mov    rax,QWORD PTR [r13+0x20]
  3e8799:	48 89 44 24 30       	mov    QWORD PTR [rsp+0x30],rax
  3e879e:	49 8b 45 38          	mov    rax,QWORD PTR [r13+0x38]
  3e87a2:	48 89 44 24 40       	mov    QWORD PTR [rsp+0x40],rax
  3e87a7:	4c 89 6c 24 18       	mov    QWORD PTR [rsp+0x18],r13
  3e87ac:	4d 8b 7d 40          	mov    r15,QWORD PTR [r13+0x40]
  3e87b0:	45 31 f6             	xor    r14d,r14d
  3e87b3:	62 f2 7d 48 79 25 83 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2bb83]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3b0>
  3e87ba:	bb c2 ff 
  3e87bd:	62 f1 fd 48 6f 2d b9 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2bbb9]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3f0>
  3e87c4:	bb c2 ff 
  3e87c7:	62 f1 fd 48 6f 35 ef 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bbef]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x430>
  3e87ce:	bb c2 ff 
  3e87d1:	62 71 fd 48 7f 44 24 	vmovdqa64 ZMMWORD PTR [rsp+0x180],zmm8
  3e87d8:	06 
  3e87d9:	62 71 fd 48 7f 4c 24 	vmovdqa64 ZMMWORD PTR [rsp+0x140],zmm9
  3e87e0:	05 
  3e87e1:	62 71 fd 48 7f 54 24 	vmovdqa64 ZMMWORD PTR [rsp+0x100],zmm10
  3e87e8:	04 
  3e87e9:	62 71 fd 48 7f 5c 24 	vmovdqa64 ZMMWORD PTR [rsp+0xc0],zmm11
  3e87f0:	03 
  3e87f1:	62 f1 fd 48 7f 7c 24 	vmovdqa64 ZMMWORD PTR [rsp+0x80],zmm7
  3e87f8:	02 
  3e87f9:	eb 44                	jmp    3e883f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x29f>
  3e87fb:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  3e8800:	49 8d 5e 40          	lea    rbx,[r14+0x40]
  3e8804:	49 81 c6 83 00 00 00 	add    r14,0x83
  3e880b:	4c 3b 74 24 10       	cmp    r14,QWORD PTR [rsp+0x10]
  3e8810:	49 89 de             	mov    r14,rbx
  3e8813:	62 f1 fd 48 6f 35 a3 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bba3]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x430>
  3e881a:	bb c2 ff 
  3e881d:	62 f1 fd 48 6f 7c 24 	vmovdqa64 zmm7,ZMMWORD PTR [rsp+0x80]
  3e8824:	02 
  3e8825:	62 f2 7d 48 79 25 11 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2bb11]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3b0>
  3e882c:	bb c2 ff 
  3e882f:	62 f1 fd 48 6f 2d 47 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2bb47]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3f0>
  3e8836:	bb c2 ff 
  3e8839:	0f 87 16 02 00 00    	ja     3e8a55 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x4b5>
  3e883f:	48 8b 44 24 20       	mov    rax,QWORD PTR [rsp+0x20]
  3e8844:	62 b1 fe 48 6f 04 30 	vmovdqu64 zmm0,ZMMWORD PTR [rax+r14*1]
  3e884b:	62 b1 fe 48 6f 8c 30 	vmovdqu64 zmm1,ZMMWORD PTR [rax+r14*1+0x1]
  3e8852:	01 00 00 00 
  3e8856:	62 b1 fe 48 6f 94 30 	vmovdqu64 zmm2,ZMMWORD PTR [rax+r14*1+0x2]
  3e885d:	02 00 00 00 
  3e8861:	62 b1 fe 48 6f 9c 30 	vmovdqu64 zmm3,ZMMWORD PTR [rax+r14*1+0x3]
  3e8868:	03 00 00 00 
  3e886c:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8872:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e8878:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e887e:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8884:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e888a:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8890:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8896:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e889c:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e88a2:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e88a8:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e88ae:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e88b4:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e88ba:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e88c0:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e88c6:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e88cc:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e88d2:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e88d8:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e88de:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e88e4:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e88ea:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e88f0:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e88f6:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e88fc:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e8903:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e8909:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e890f:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e8915:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e891a:	0f 84 e0 fe ff ff    	je     3e8800 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x260>
  3e8920:	c4 61 fb 93 e8       	kmovq  r13,k0
  3e8925:	66 66 2e 0f 1f 84 00 	data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e892c:	00 00 00 00 
  3e8930:	f3 49 0f bc dd       	tzcnt  rbx,r13
  3e8935:	4c 09 f3             	or     rbx,r14
  3e8938:	49 8b 04 24          	mov    rax,QWORD PTR [r12]
  3e893c:	48 39 d8             	cmp    rax,rbx
  3e893f:	48 0f 46 c3          	cmovbe rax,rbx
  3e8943:	48 83 c0 0c          	add    rax,0xc
  3e8947:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e894b:	48 8b 4c 24 50       	mov    rcx,QWORD PTR [rsp+0x50]
  3e8950:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e8953:	48 01 d9             	add    rcx,rbx
  3e8956:	48 39 c8             	cmp    rax,rcx
  3e8959:	0f 87 8f 00 00 00    	ja     3e89ee <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x44e>
  3e895f:	48 8b 54 24 28       	mov    rdx,QWORD PTR [rsp+0x28]
  3e8964:	48 29 da             	sub    rdx,rbx
  3e8967:	0f 82 4c 02 00 00    	jb     3e8bb9 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x619>
  3e896d:	48 83 fa 03          	cmp    rdx,0x3
  3e8971:	0f 86 5d 02 00 00    	jbe    3e8bd4 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x634>
  3e8977:	48 8b 44 24 48       	mov    rax,QWORD PTR [rsp+0x48]
  3e897c:	8b 14 18             	mov    edx,DWORD PTR [rax+rbx*1]
  3e897f:	69 c2 00 b9 79 37    	imul   eax,edx,0x3779b900
  3e8985:	48 8b 4c 24 30       	mov    rcx,QWORD PTR [rsp+0x30]
  3e898a:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e898d:	c1 e8 13             	shr    eax,0x13
  3e8990:	8b 04 c1             	mov    eax,DWORD PTR [rcx+rax*8]
  3e8993:	89 d1                	mov    ecx,edx
  3e8995:	c1 e9 18             	shr    ecx,0x18
  3e8998:	0f a3 c8             	bt     eax,ecx
  3e899b:	73 39                	jae    3e89d6 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x436>
  3e899d:	48 8b 7c 24 40       	mov    rdi,QWORD PTR [rsp+0x40]
  3e89a2:	48 89 de             	mov    rsi,rbx
  3e89a5:	4c 89 f9             	mov    rcx,r15
  3e89a8:	c5 f8 77             	vzeroupper
  3e89ab:	e8 80 86 01 00       	call   401030 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#0}>
  3e89b0:	62 71 fd 48 6f 5c 24 	vmovdqa64 zmm11,ZMMWORD PTR [rsp+0xc0]
  3e89b7:	03 
  3e89b8:	62 71 fd 48 6f 54 24 	vmovdqa64 zmm10,ZMMWORD PTR [rsp+0x100]
  3e89bf:	04 
  3e89c0:	62 71 fd 48 6f 4c 24 	vmovdqa64 zmm9,ZMMWORD PTR [rsp+0x140]
  3e89c7:	05 
  3e89c8:	62 71 fd 48 6f 44 24 	vmovdqa64 zmm8,ZMMWORD PTR [rsp+0x180]
  3e89cf:	06 
  3e89d0:	48 83 f8 01          	cmp    rax,0x1
  3e89d4:	74 64                	je     3e8a3a <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x49a>
  3e89d6:	49 83 3f ff          	cmp    QWORD PTR [r15],0xffffffffffffffff
  3e89da:	75 54                	jne    3e8a30 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x490>
  3e89dc:	49 8d 45 ff          	lea    rax,[r13-0x1]
  3e89e0:	49 21 c5             	and    r13,rax
  3e89e3:	0f 85 47 ff ff ff    	jne    3e8930 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x390>
  3e89e9:	e9 12 fe ff ff       	jmp    3e8800 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x260>
  3e89ee:	48 8b 74 24 18       	mov    rsi,QWORD PTR [rsp+0x18]
  3e89f3:	48 8b 56 18          	mov    rdx,QWORD PTR [rsi+0x18]
  3e89f7:	31 c9                	xor    ecx,ecx
  3e89f9:	48 8b 44 24 30       	mov    rax,QWORD PTR [rsp+0x30]
  3e89fe:	48 2b 58 20          	sub    rbx,QWORD PTR [rax+0x20]
  3e8a02:	48 0f 43 cb          	cmovae rcx,rbx
  3e8a06:	b8 01 00 00 00       	mov    eax,0x1
  3e8a0b:	48 39 d1             	cmp    rcx,rdx
  3e8a0e:	73 2f                	jae    3e8a3f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x49f>
  3e8a10:	48 8b 76 10          	mov    rsi,QWORD PTR [rsi+0x10]
  3e8a14:	48 8b 7c 24 08       	mov    rdi,QWORD PTR [rsp+0x8]
  3e8a19:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  3e8a20:	80 3c 0e bf          	cmp    BYTE PTR [rsi+rcx*1],0xbf
  3e8a24:	7f 2a                	jg     3e8a50 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x4b0>
  3e8a26:	48 ff c1             	inc    rcx
  3e8a29:	48 39 d1             	cmp    rcx,rdx
  3e8a2c:	72 f2                	jb     3e8a20 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x480>
  3e8a2e:	eb 14                	jmp    3e8a44 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x4a4>
  3e8a30:	48 ff c3             	inc    rbx
  3e8a33:	31 c0                	xor    eax,eax
  3e8a35:	48 89 da             	mov    rdx,rbx
  3e8a38:	eb 05                	jmp    3e8a3f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x49f>
  3e8a3a:	b8 01 00 00 00       	mov    eax,0x1
  3e8a3f:	48 8b 7c 24 08       	mov    rdi,QWORD PTR [rsp+0x8]
  3e8a44:	48 89 07             	mov    QWORD PTR [rdi],rax
  3e8a47:	48 89 57 08          	mov    QWORD PTR [rdi+0x8],rdx
  3e8a4b:	e9 3f 01 00 00       	jmp    3e8b8f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5ef>
  3e8a50:	48 89 ca             	mov    rdx,rcx
  3e8a53:	eb ef                	jmp    3e8a44 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x4a4>
  3e8a55:	48 8d 43 03          	lea    rax,[rbx+0x3]
  3e8a59:	48 8b 4c 24 10       	mov    rcx,QWORD PTR [rsp+0x10]
  3e8a5e:	48 39 c8             	cmp    rax,rcx
  3e8a61:	0f 83 3a 01 00 00    	jae    3e8ba1 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x601>
  3e8a67:	48 8b 44 24 20       	mov    rax,QWORD PTR [rsp+0x20]
  3e8a6c:	62 f1 fe 48 6f 84 08 	vmovdqu64 zmm0,ZMMWORD PTR [rax+rcx*1-0x43]
  3e8a73:	bd ff ff ff 
  3e8a77:	62 f1 fe 48 6f 8c 08 	vmovdqu64 zmm1,ZMMWORD PTR [rax+rcx*1-0x42]
  3e8a7e:	be ff ff ff 
  3e8a82:	62 f1 fe 48 6f 94 08 	vmovdqu64 zmm2,ZMMWORD PTR [rax+rcx*1-0x41]
  3e8a89:	bf ff ff ff 
  3e8a8d:	62 f1 fe 48 6f 5c 08 	vmovdqu64 zmm3,ZMMWORD PTR [rax+rcx*1-0x40]
  3e8a94:	ff 
  3e8a95:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8a9b:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e8aa1:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8aa7:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8aad:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e8ab3:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8ab9:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8abf:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e8ac5:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8acb:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e8ad1:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8ad7:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e8add:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e8ae3:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8ae9:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e8aef:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e8af5:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e8afb:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8b01:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e8b07:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e8b0d:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e8b13:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e8b19:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8b1f:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e8b25:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e8b2c:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e8b32:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e8b38:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e8b3e:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e8b43:	4c 8b 64 24 08       	mov    r12,QWORD PTR [rsp+0x8]
  3e8b48:	4c 8b 6c 24 18       	mov    r13,QWORD PTR [rsp+0x18]
  3e8b4d:	74 5c                	je     3e8bab <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x60b>
  3e8b4f:	48 8b 44 24 10       	mov    rax,QWORD PTR [rsp+0x10]
  3e8b54:	4c 8d 70 bd          	lea    r14,[rax-0x43]
  3e8b58:	c4 61 fb 93 f8       	kmovq  r15,k0
  3e8b5d:	eb 09                	jmp    3e8b68 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5c8>
  3e8b5f:	49 8d 47 ff          	lea    rax,[r15-0x1]
  3e8b63:	49 21 c7             	and    r15,rax
  3e8b66:	74 43                	je     3e8bab <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x60b>
  3e8b68:	f3 49 0f bc f7       	tzcnt  rsi,r15
  3e8b6d:	4c 01 f6             	add    rsi,r14
  3e8b70:	48 39 de             	cmp    rsi,rbx
  3e8b73:	72 ea                	jb     3e8b5f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5bf>
  3e8b75:	4c 89 ef             	mov    rdi,r13
  3e8b78:	c5 f8 77             	vzeroupper
  3e8b7b:	e8 40 88 01 00       	call   4013c0 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>
  3e8b80:	48 83 f8 02          	cmp    rax,0x2
  3e8b84:	74 d9                	je     3e8b5f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5bf>
  3e8b86:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e8b8a:	49 89 54 24 08       	mov    QWORD PTR [r12+0x8],rdx
  3e8b8f:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  3e8b93:	5b                   	pop    rbx
  3e8b94:	41 5c                	pop    r12
  3e8b96:	41 5d                	pop    r13
  3e8b98:	41 5e                	pop    r14
  3e8b9a:	41 5f                	pop    r15
  3e8b9c:	5d                   	pop    rbp
  3e8b9d:	c5 f8 77             	vzeroupper
  3e8ba0:	c3                   	ret
  3e8ba1:	4c 8b 64 24 08       	mov    r12,QWORD PTR [rsp+0x8]
  3e8ba6:	e9 88 fb ff ff       	jmp    3e8733 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x193>
  3e8bab:	48 8b 5c 24 10       	mov    rbx,QWORD PTR [rsp+0x10]
  3e8bb0:	48 83 c3 fd          	add    rbx,0xfffffffffffffffd
  3e8bb4:	e9 7a fb ff ff       	jmp    3e8733 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x193>
  3e8bb9:	48 8d 0d 50 7c 10 00 	lea    rcx,[rip+0x107c50]        # 4f0810 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1bc0>
  3e8bc0:	48 89 df             	mov    rdi,rbx
  3e8bc3:	48 8b 54 24 28       	mov    rdx,QWORD PTR [rsp+0x28]
  3e8bc8:	48 89 d6             	mov    rsi,rdx
  3e8bcb:	c5 f8 77             	vzeroupper
  3e8bce:	ff 15 44 e4 10 00    	call   QWORD PTR [rip+0x10e444]        # 4f7018 <_DYNAMIC+0x280>
  3e8bd4:	48 8d 0d 9d a7 10 00 	lea    rcx,[rip+0x10a79d]        # 4f3378 <matcher_rs::views::mapping::NORMALIZE+0x220>
  3e8bdb:	be 04 00 00 00       	mov    esi,0x4
  3e8be0:	31 ff                	xor    edi,edi
  3e8be2:	c5 f8 77             	vzeroupper
  3e8be5:	ff 15 2d e4 10 00    	call   QWORD PTR [rip+0x10e42d]        # 4f7018 <_DYNAMIC+0x280>
  3e8beb:	cc                   	int3
  3e8bec:	cc                   	int3
  3e8bed:	cc                   	int3
  3e8bee:	cc                   	int3
  3e8bef:	cc                   	int3

00000000003e8bf0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>>:
  3e8bf0:	55                   	push   rbp
  3e8bf1:	48 89 e5             	mov    rbp,rsp
  3e8bf4:	41 57                	push   r15
  3e8bf6:	41 56                	push   r14
  3e8bf8:	41 55                	push   r13
  3e8bfa:	41 54                	push   r12
  3e8bfc:	53                   	push   rbx
  3e8bfd:	48 83 e4 c0          	and    rsp,0xffffffffffffffc0
  3e8c01:	48 81 ec 00 03 00 00 	sub    rsp,0x300
  3e8c08:	4d 89 c5             	mov    r13,r8
  3e8c0b:	49 89 f7             	mov    r15,rsi
  3e8c0e:	49 89 fc             	mov    r12,rdi
  3e8c11:	48 83 f9 43          	cmp    rcx,0x43
  3e8c15:	0f 83 7a 01 00 00    	jae    3e8d95 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x1a5>
  3e8c1b:	48 8d 59 fd          	lea    rbx,[rcx-0x3]
  3e8c1f:	48 89 5c 24 58       	mov    QWORD PTR [rsp+0x58],rbx
  3e8c24:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e8c2b:	48 89 ce             	mov    rsi,rcx
  3e8c2e:	89 d9                	mov    ecx,ebx
  3e8c30:	48 d3 e0             	shl    rax,cl
  3e8c33:	48 f7 d0             	not    rax
  3e8c36:	48 89 44 24 38       	mov    QWORD PTR [rsp+0x38],rax
  3e8c3b:	48 89 54 24 60       	mov    QWORD PTR [rsp+0x60],rdx
  3e8c40:	48 89 74 24 68       	mov    QWORD PTR [rsp+0x68],rsi
  3e8c45:	48 8d 44 24 58       	lea    rax,[rsp+0x58]
  3e8c4a:	48 89 44 24 70       	mov    QWORD PTR [rsp+0x70],rax
  3e8c4f:	48 8d 44 24 38       	lea    rax,[rsp+0x38]
  3e8c54:	48 89 44 24 78       	mov    QWORD PTR [rsp+0x78],rax
  3e8c59:	48 8d bc 24 c0 01 00 	lea    rdi,[rsp+0x1c0]
  3e8c60:	00 
  3e8c61:	48 8d 74 24 60       	lea    rsi,[rsp+0x60]
  3e8c66:	e8 45 61 ff ff       	call   3dedb0 <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>>
  3e8c6b:	62 f1 fd 48 6f 44 24 	vmovdqa64 zmm0,ZMMWORD PTR [rsp+0x1c0]
  3e8c72:	07 
  3e8c73:	62 f1 fd 48 6f 4c 24 	vmovdqa64 zmm1,ZMMWORD PTR [rsp+0x200]
  3e8c7a:	08 
  3e8c7b:	62 f1 fd 48 6f 54 24 	vmovdqa64 zmm2,ZMMWORD PTR [rsp+0x240]
  3e8c82:	09 
  3e8c83:	62 f1 fd 48 6f 5c 24 	vmovdqa64 zmm3,ZMMWORD PTR [rsp+0x280]
  3e8c8a:	0a 
  3e8c8b:	62 f2 7d 48 79 25 6b 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2b76b]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x470>
  3e8c92:	b7 c2 ff 
  3e8c95:	62 f2 75 48 04 ec    	vpmaddubsw zmm5,zmm1,zmm4
  3e8c9b:	62 f1 fd 48 6f 35 9b 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2b79b]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4b0>
  3e8ca2:	b7 c2 ff 
  3e8ca5:	62 f1 75 48 d5 fe    	vpmullw zmm7,zmm1,zmm6
  3e8cab:	62 71 fd 48 6f 05 cb 	vmovdqa64 zmm8,ZMMWORD PTR [rip+0xffffffffffc2b7cb]        # 14480 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4f0>
  3e8cb2:	b7 c2 ff 
  3e8cb5:	62 f2 3d 48 7d fd    	vpermt2b zmm7,zmm8,zmm5
  3e8cbb:	62 f1 45 48 fc e8    	vpaddb zmm5,zmm7,zmm0
  3e8cc1:	62 d2 55 48 8d 2f    	vpermb zmm5,zmm5,ZMMWORD PTR [r15]
  3e8cc7:	62 72 6d 48 04 cc    	vpmaddubsw zmm9,zmm2,zmm4
  3e8ccd:	62 71 6d 48 d5 d6    	vpmullw zmm10,zmm2,zmm6
  3e8cd3:	62 52 3d 48 7d d1    	vpermt2b zmm10,zmm8,zmm9
  3e8cd9:	62 f1 2d 48 fc c9    	vpaddb zmm1,zmm10,zmm1
  3e8cdf:	62 d2 75 48 8d 4f 01 	vpermb zmm1,zmm1,ZMMWORD PTR [r15+0x40]
  3e8ce6:	62 72 7d 48 04 cc    	vpmaddubsw zmm9,zmm0,zmm4
  3e8cec:	62 f1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm6
  3e8cf2:	62 d2 3d 48 7d c1    	vpermt2b zmm0,zmm8,zmm9
  3e8cf8:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8cfe:	62 d2 7d 48 8d 47 02 	vpermb zmm0,zmm0,ZMMWORD PTR [r15+0x80]
  3e8d05:	62 f2 65 48 04 e4    	vpmaddubsw zmm4,zmm3,zmm4
  3e8d0b:	62 f1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm6
  3e8d11:	62 f2 3d 48 7d f4    	vpermt2b zmm6,zmm8,zmm4
  3e8d17:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8d1d:	62 d2 6d 48 8d 57 03 	vpermb zmm2,zmm2,ZMMWORD PTR [r15+0xc0]
  3e8d24:	62 f3 f5 48 25 c5 80 	vpternlogq zmm0,zmm1,zmm5,0x80
  3e8d2b:	62 f1 65 48 fc cf    	vpaddb zmm1,zmm3,zmm7
  3e8d31:	62 d2 75 48 8d 4f 04 	vpermb zmm1,zmm1,ZMMWORD PTR [r15+0x100]
  3e8d38:	62 f3 fd 48 25 ca 80 	vpternlogq zmm1,zmm0,zmm2,0x80
  3e8d3f:	c4 e1 f8 90 44 24 38 	kmovq  k0,QWORD PTR [rsp+0x38]
  3e8d46:	62 f2 75 48 26 c9    	vptestmb k1,zmm1,zmm1
  3e8d4c:	c4 e1 f8 99 c1       	ktestq k0,k1
  3e8d51:	74 30                	je     3e8d83 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x193>
  3e8d53:	c4 e1 fc 41 c1       	kandq  k0,k0,k1
  3e8d58:	c4 61 fb 93 f0       	kmovq  r14,k0
  3e8d5d:	0f 1f 00             	nop    DWORD PTR [rax]
  3e8d60:	f3 49 0f bc f6       	tzcnt  rsi,r14
  3e8d65:	4c 89 ef             	mov    rdi,r13
  3e8d68:	c5 f8 77             	vzeroupper
  3e8d6b:	e8 50 8a 01 00       	call   4017c0 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>
  3e8d70:	48 83 f8 02          	cmp    rax,0x2
  3e8d74:	0f 85 5c 04 00 00    	jne    3e91d6 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5e6>
  3e8d7a:	49 8d 46 ff          	lea    rax,[r14-0x1]
  3e8d7e:	49 21 c6             	and    r14,rax
  3e8d81:	75 dd                	jne    3e8d60 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x170>
  3e8d83:	49 89 5c 24 08       	mov    QWORD PTR [r12+0x8],rbx
  3e8d88:	49 c7 04 24 02 00 00 	mov    QWORD PTR [r12],0x2
  3e8d8f:	00 
  3e8d90:	e9 4a 04 00 00       	jmp    3e91df <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5ef>
  3e8d95:	48 89 54 24 20       	mov    QWORD PTR [rsp+0x20],rdx
  3e8d9a:	48 89 4c 24 10       	mov    QWORD PTR [rsp+0x10],rcx
  3e8d9f:	4c 89 64 24 08       	mov    QWORD PTR [rsp+0x8],r12
  3e8da4:	62 d1 fe 48 6f 3f    	vmovdqu64 zmm7,ZMMWORD PTR [r15]
  3e8daa:	62 51 fe 48 6f 5f 01 	vmovdqu64 zmm11,ZMMWORD PTR [r15+0x40]
  3e8db1:	62 51 fe 48 6f 57 02 	vmovdqu64 zmm10,ZMMWORD PTR [r15+0x80]
  3e8db8:	62 51 fe 48 6f 4f 03 	vmovdqu64 zmm9,ZMMWORD PTR [r15+0xc0]
  3e8dbf:	62 51 fe 48 6f 47 04 	vmovdqu64 zmm8,ZMMWORD PTR [r15+0x100]
  3e8dc6:	4d 8b 65 00          	mov    r12,QWORD PTR [r13+0x0]
  3e8dca:	49 8b 45 08          	mov    rax,QWORD PTR [r13+0x8]
  3e8dce:	48 89 44 24 50       	mov    QWORD PTR [rsp+0x50],rax
  3e8dd3:	49 8b 45 30          	mov    rax,QWORD PTR [r13+0x30]
  3e8dd7:	48 89 44 24 28       	mov    QWORD PTR [rsp+0x28],rax
  3e8ddc:	49 8b 45 28          	mov    rax,QWORD PTR [r13+0x28]
  3e8de0:	48 89 44 24 48       	mov    QWORD PTR [rsp+0x48],rax
  3e8de5:	49 8b 45 20          	mov    rax,QWORD PTR [r13+0x20]
  3e8de9:	48 89 44 24 30       	mov    QWORD PTR [rsp+0x30],rax
  3e8dee:	49 8b 45 38          	mov    rax,QWORD PTR [r13+0x38]
  3e8df2:	48 89 44 24 40       	mov    QWORD PTR [rsp+0x40],rax
  3e8df7:	4c 89 6c 24 18       	mov    QWORD PTR [rsp+0x18],r13
  3e8dfc:	4d 8b 7d 40          	mov    r15,QWORD PTR [r13+0x40]
  3e8e00:	45 31 f6             	xor    r14d,r14d
  3e8e03:	62 f2 7d 48 79 25 f3 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2b5f3]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x470>
  3e8e0a:	b5 c2 ff 
  3e8e0d:	62 f1 fd 48 6f 2d 29 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2b629]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4b0>
  3e8e14:	b6 c2 ff 
  3e8e17:	62 f1 fd 48 6f 35 5f 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2b65f]        # 14480 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4f0>
  3e8e1e:	b6 c2 ff 
  3e8e21:	62 71 fd 48 7f 44 24 	vmovdqa64 ZMMWORD PTR [rsp+0x180],zmm8
  3e8e28:	06 
  3e8e29:	62 71 fd 48 7f 4c 24 	vmovdqa64 ZMMWORD PTR [rsp+0x140],zmm9
  3e8e30:	05 
  3e8e31:	62 71 fd 48 7f 54 24 	vmovdqa64 ZMMWORD PTR [rsp+0x100],zmm10
  3e8e38:	04 
  3e8e39:	62 71 fd 48 7f 5c 24 	vmovdqa64 ZMMWORD PTR [rsp+0xc0],zmm11
  3e8e40:	03 
  3e8e41:	62 f1 fd 48 7f 7c 24 	vmovdqa64 ZMMWORD PTR [rsp+0x80],zmm7
  3e8e48:	02 
  3e8e49:	eb 44                	jmp    3e8e8f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x29f>
  3e8e4b:	0f 1f 44 00 00       	nop    DWORD PTR [rax+rax*1+0x0]
  3e8e50:	49 8d 5e 40          	lea    rbx,[r14+0x40]
  3e8e54:	49 81 c6 83 00 00 00 	add    r14,0x83
  3e8e5b:	4c 3b 74 24 10       	cmp    r14,QWORD PTR [rsp+0x10]
  3e8e60:	49 89 de             	mov    r14,rbx
  3e8e63:	62 f1 fd 48 6f 35 13 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2b613]        # 14480 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4f0>
  3e8e6a:	b6 c2 ff 
  3e8e6d:	62 f1 fd 48 6f 7c 24 	vmovdqa64 zmm7,ZMMWORD PTR [rsp+0x80]
  3e8e74:	02 
  3e8e75:	62 f2 7d 48 79 25 81 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2b581]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x470>
  3e8e7c:	b5 c2 ff 
  3e8e7f:	62 f1 fd 48 6f 2d b7 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2b5b7]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4b0>
  3e8e86:	b5 c2 ff 
  3e8e89:	0f 87 16 02 00 00    	ja     3e90a5 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x4b5>
  3e8e8f:	48 8b 44 24 20       	mov    rax,QWORD PTR [rsp+0x20]
  3e8e94:	62 b1 fe 48 6f 04 30 	vmovdqu64 zmm0,ZMMWORD PTR [rax+r14*1]
  3e8e9b:	62 b1 fe 48 6f 8c 30 	vmovdqu64 zmm1,ZMMWORD PTR [rax+r14*1+0x1]
  3e8ea2:	01 00 00 00 
  3e8ea6:	62 b1 fe 48 6f 94 30 	vmovdqu64 zmm2,ZMMWORD PTR [rax+r14*1+0x2]
  3e8ead:	02 00 00 00 
  3e8eb1:	62 b1 fe 48 6f 9c 30 	vmovdqu64 zmm3,ZMMWORD PTR [rax+r14*1+0x3]
  3e8eb8:	03 00 00 00 
  3e8ebc:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8ec2:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e8ec8:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8ece:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8ed4:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e8eda:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8ee0:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8ee6:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e8eec:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8ef2:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e8ef8:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8efe:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e8f04:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e8f0a:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8f10:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e8f16:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e8f1c:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e8f22:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8f28:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e8f2e:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e8f34:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e8f3a:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e8f40:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8f46:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e8f4c:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e8f53:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e8f59:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e8f5f:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e8f65:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e8f6a:	0f 84 e0 fe ff ff    	je     3e8e50 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x260>
  3e8f70:	c4 61 fb 93 e8       	kmovq  r13,k0
  3e8f75:	66 66 2e 0f 1f 84 00 	data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e8f7c:	00 00 00 00 
  3e8f80:	f3 49 0f bc dd       	tzcnt  rbx,r13
  3e8f85:	4c 09 f3             	or     rbx,r14
  3e8f88:	49 8b 04 24          	mov    rax,QWORD PTR [r12]
  3e8f8c:	48 39 d8             	cmp    rax,rbx
  3e8f8f:	48 0f 46 c3          	cmovbe rax,rbx
  3e8f93:	48 83 c0 0c          	add    rax,0xc
  3e8f97:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e8f9b:	48 8b 4c 24 50       	mov    rcx,QWORD PTR [rsp+0x50]
  3e8fa0:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e8fa3:	48 01 d9             	add    rcx,rbx
  3e8fa6:	48 39 c8             	cmp    rax,rcx
  3e8fa9:	0f 87 8f 00 00 00    	ja     3e903e <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x44e>
  3e8faf:	48 8b 54 24 28       	mov    rdx,QWORD PTR [rsp+0x28]
  3e8fb4:	48 29 da             	sub    rdx,rbx
  3e8fb7:	0f 82 4c 02 00 00    	jb     3e9209 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x619>
  3e8fbd:	48 83 fa 03          	cmp    rdx,0x3
  3e8fc1:	0f 86 5d 02 00 00    	jbe    3e9224 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x634>
  3e8fc7:	48 8b 44 24 48       	mov    rax,QWORD PTR [rsp+0x48]
  3e8fcc:	8b 14 18             	mov    edx,DWORD PTR [rax+rbx*1]
  3e8fcf:	69 c2 00 b9 79 37    	imul   eax,edx,0x3779b900
  3e8fd5:	48 8b 4c 24 30       	mov    rcx,QWORD PTR [rsp+0x30]
  3e8fda:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e8fdd:	c1 e8 13             	shr    eax,0x13
  3e8fe0:	8b 04 c1             	mov    eax,DWORD PTR [rcx+rax*8]
  3e8fe3:	89 d1                	mov    ecx,edx
  3e8fe5:	c1 e9 18             	shr    ecx,0x18
  3e8fe8:	0f a3 c8             	bt     eax,ecx
  3e8feb:	73 39                	jae    3e9026 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x436>
  3e8fed:	48 8b 7c 24 40       	mov    rdi,QWORD PTR [rsp+0x40]
  3e8ff2:	48 89 de             	mov    rsi,rbx
  3e8ff5:	4c 89 f9             	mov    rcx,r15
  3e8ff8:	c5 f8 77             	vzeroupper
  3e8ffb:	e8 f0 84 01 00       	call   4014f0 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#0}>
  3e9000:	62 71 fd 48 6f 5c 24 	vmovdqa64 zmm11,ZMMWORD PTR [rsp+0xc0]
  3e9007:	03 
  3e9008:	62 71 fd 48 6f 54 24 	vmovdqa64 zmm10,ZMMWORD PTR [rsp+0x100]
  3e900f:	04 
  3e9010:	62 71 fd 48 6f 4c 24 	vmovdqa64 zmm9,ZMMWORD PTR [rsp+0x140]
  3e9017:	05 
  3e9018:	62 71 fd 48 6f 44 24 	vmovdqa64 zmm8,ZMMWORD PTR [rsp+0x180]
  3e901f:	06 
  3e9020:	48 83 f8 01          	cmp    rax,0x1
  3e9024:	74 64                	je     3e908a <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x49a>
  3e9026:	49 83 3f ff          	cmp    QWORD PTR [r15],0xffffffffffffffff
  3e902a:	75 54                	jne    3e9080 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x490>
  3e902c:	49 8d 45 ff          	lea    rax,[r13-0x1]
  3e9030:	49 21 c5             	and    r13,rax
  3e9033:	0f 85 47 ff ff ff    	jne    3e8f80 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x390>
  3e9039:	e9 12 fe ff ff       	jmp    3e8e50 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x260>
  3e903e:	48 8b 74 24 18       	mov    rsi,QWORD PTR [rsp+0x18]
  3e9043:	48 8b 56 18          	mov    rdx,QWORD PTR [rsi+0x18]
  3e9047:	31 c9                	xor    ecx,ecx
  3e9049:	48 8b 44 24 30       	mov    rax,QWORD PTR [rsp+0x30]
  3e904e:	48 2b 58 20          	sub    rbx,QWORD PTR [rax+0x20]
  3e9052:	48 0f 43 cb          	cmovae rcx,rbx
  3e9056:	b8 01 00 00 00       	mov    eax,0x1
  3e905b:	48 39 d1             	cmp    rcx,rdx
  3e905e:	73 2f                	jae    3e908f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x49f>
  3e9060:	48 8b 76 10          	mov    rsi,QWORD PTR [rsi+0x10]
  3e9064:	48 8b 7c 24 08       	mov    rdi,QWORD PTR [rsp+0x8]
  3e9069:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  3e9070:	80 3c 0e bf          	cmp    BYTE PTR [rsi+rcx*1],0xbf
  3e9074:	7f 2a                	jg     3e90a0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x4b0>
  3e9076:	48 ff c1             	inc    rcx
  3e9079:	48 39 d1             	cmp    rcx,rdx
  3e907c:	72 f2                	jb     3e9070 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x480>
  3e907e:	eb 14                	jmp    3e9094 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x4a4>
  3e9080:	48 ff c3             	inc    rbx
  3e9083:	31 c0                	xor    eax,eax
  3e9085:	48 89 da             	mov    rdx,rbx
  3e9088:	eb 05                	jmp    3e908f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x49f>
  3e908a:	b8 01 00 00 00       	mov    eax,0x1
  3e908f:	48 8b 7c 24 08       	mov    rdi,QWORD PTR [rsp+0x8]
  3e9094:	48 89 07             	mov    QWORD PTR [rdi],rax
  3e9097:	48 89 57 08          	mov    QWORD PTR [rdi+0x8],rdx
  3e909b:	e9 3f 01 00 00       	jmp    3e91df <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5ef>
  3e90a0:	48 89 ca             	mov    rdx,rcx
  3e90a3:	eb ef                	jmp    3e9094 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x4a4>
  3e90a5:	48 8d 43 03          	lea    rax,[rbx+0x3]
  3e90a9:	48 8b 4c 24 10       	mov    rcx,QWORD PTR [rsp+0x10]
  3e90ae:	48 39 c8             	cmp    rax,rcx
  3e90b1:	0f 83 3a 01 00 00    	jae    3e91f1 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x601>
  3e90b7:	48 8b 44 24 20       	mov    rax,QWORD PTR [rsp+0x20]
  3e90bc:	62 f1 fe 48 6f 84 08 	vmovdqu64 zmm0,ZMMWORD PTR [rax+rcx*1-0x43]
  3e90c3:	bd ff ff ff 
  3e90c7:	62 f1 fe 48 6f 8c 08 	vmovdqu64 zmm1,ZMMWORD PTR [rax+rcx*1-0x42]
  3e90ce:	be ff ff ff 
  3e90d2:	62 f1 fe 48 6f 94 08 	vmovdqu64 zmm2,ZMMWORD PTR [rax+rcx*1-0x41]
  3e90d9:	bf ff ff ff 
  3e90dd:	62 f1 fe 48 6f 5c 08 	vmovdqu64 zmm3,ZMMWORD PTR [rax+rcx*1-0x40]
  3e90e4:	ff 
  3e90e5:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e90eb:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e90f1:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e90f7:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e90fd:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e9103:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e9109:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e910f:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e9115:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e911b:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e9121:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e9127:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e912d:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e9133:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e9139:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e913f:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e9145:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e914b:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e9151:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e9157:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e915d:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e9163:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e9169:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e916f:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e9175:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e917c:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e9182:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e9188:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e918e:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e9193:	4c 8b 64 24 08       	mov    r12,QWORD PTR [rsp+0x8]
  3e9198:	4c 8b 6c 24 18       	mov    r13,QWORD PTR [rsp+0x18]
  3e919d:	74 5c                	je     3e91fb <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x60b>
  3e919f:	48 8b 44 24 10       	mov    rax,QWORD PTR [rsp+0x10]
  3e91a4:	4c 8d 70 bd          	lea    r14,[rax-0x43]
  3e91a8:	c4 61 fb 93 f8       	kmovq  r15,k0
  3e91ad:	eb 09                	jmp    3e91b8 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5c8>
  3e91af:	49 8d 47 ff          	lea    rax,[r15-0x1]
  3e91b3:	49 21 c7             	and    r15,rax
  3e91b6:	74 43                	je     3e91fb <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x60b>
  3e91b8:	f3 49 0f bc f7       	tzcnt  rsi,r15
  3e91bd:	4c 01 f6             	add    rsi,r14
  3e91c0:	48 39 de             	cmp    rsi,rbx
  3e91c3:	72 ea                	jb     3e91af <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5bf>
  3e91c5:	4c 89 ef             	mov    rdi,r13
  3e91c8:	c5 f8 77             	vzeroupper
  3e91cb:	e8 f0 85 01 00       	call   4017c0 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>
  3e91d0:	48 83 f8 02          	cmp    rax,0x2
  3e91d4:	74 d9                	je     3e91af <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5bf>
  3e91d6:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e91da:	49 89 54 24 08       	mov    QWORD PTR [r12+0x8],rdx
  3e91df:	48 8d 65 d8          	lea    rsp,[rbp-0x28]
  3e91e3:	5b                   	pop    rbx
  3e91e4:	41 5c                	pop    r12
  3e91e6:	41 5d                	pop    r13
  3e91e8:	41 5e                	pop    r14
  3e91ea:	41 5f                	pop    r15
  3e91ec:	5d                   	pop    rbp
  3e91ed:	c5 f8 77             	vzeroupper
  3e91f0:	c3                   	ret
  3e91f1:	4c 8b 64 24 08       	mov    r12,QWORD PTR [rsp+0x8]
  3e91f6:	e9 88 fb ff ff       	jmp    3e8d83 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x193>
  3e91fb:	48 8b 5c 24 10       	mov    rbx,QWORD PTR [rsp+0x10]
  3e9200:	48 83 c3 fd          	add    rbx,0xfffffffffffffffd
  3e9204:	e9 7a fb ff ff       	jmp    3e8d83 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x193>
  3e9209:	48 8d 0d 00 76 10 00 	lea    rcx,[rip+0x107600]        # 4f0810 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.16114947765436415843+0x1bc0>
  3e9210:	48 89 df             	mov    rdi,rbx
  3e9213:	48 8b 54 24 28       	mov    rdx,QWORD PTR [rsp+0x28]
  3e9218:	48 89 d6             	mov    rsi,rdx
  3e921b:	c5 f8 77             	vzeroupper
  3e921e:	ff 15 f4 dd 10 00    	call   QWORD PTR [rip+0x10ddf4]        # 4f7018 <_DYNAMIC+0x280>
  3e9224:	48 8d 0d 4d a1 10 00 	lea    rcx,[rip+0x10a14d]        # 4f3378 <matcher_rs::views::mapping::NORMALIZE+0x220>
  3e922b:	be 04 00 00 00       	mov    esi,0x4
  3e9230:	31 ff                	xor    edi,edi
  3e9232:	c5 f8 77             	vzeroupper
  3e9235:	ff 15 dd dd 10 00    	call   QWORD PTR [rip+0x10dddd]        # 4f7018 <_DYNAMIC+0x280>
  3e923b:	cc                   	int3
  3e923c:	cc                   	int3
  3e923d:	cc                   	int3
  3e923e:	cc                   	int3
  3e923f:	cc                   	int3

00000000003e9dd0 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>>:
  3e9dd0:	49 89 d0             	mov    r8,rdx
  3e9dd3:	48 83 fa 43          	cmp    rdx,0x43
  3e9dd7:	0f 83 69 01 00 00    	jae    3e9f46 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x176>
  3e9ddd:	55                   	push   rbp
  3e9dde:	48 89 e5             	mov    rbp,rsp
  3e9de1:	41 56                	push   r14
  3e9de3:	53                   	push   rbx
  3e9de4:	48 83 e4 c0          	and    rsp,0xffffffffffffffc0
  3e9de8:	48 81 ec 80 01 00 00 	sub    rsp,0x180
  3e9def:	49 83 f8 03          	cmp    r8,0x3
  3e9df3:	0f 82 7a 03 00 00    	jb     3ea173 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3a3>
  3e9df9:	4c 89 c1             	mov    rcx,r8
  3e9dfc:	48 83 c1 fd          	add    rcx,0xfffffffffffffffd
  3e9e00:	48 89 4c 24 18       	mov    QWORD PTR [rsp+0x18],rcx
  3e9e05:	0f 84 68 03 00 00    	je     3ea173 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3a3>
  3e9e0b:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e9e12:	48 d3 e0             	shl    rax,cl
  3e9e15:	48 f7 d0             	not    rax
  3e9e18:	48 89 44 24 10       	mov    QWORD PTR [rsp+0x10],rax
  3e9e1d:	48 89 74 24 20       	mov    QWORD PTR [rsp+0x20],rsi
  3e9e22:	4c 89 44 24 28       	mov    QWORD PTR [rsp+0x28],r8
  3e9e27:	48 8d 44 24 18       	lea    rax,[rsp+0x18]
  3e9e2c:	48 89 44 24 30       	mov    QWORD PTR [rsp+0x30],rax
  3e9e31:	48 8d 44 24 10       	lea    rax,[rsp+0x10]
  3e9e36:	48 89 44 24 38       	mov    QWORD PTR [rsp+0x38],rax
  3e9e3b:	48 8d 44 24 40       	lea    rax,[rsp+0x40]
  3e9e40:	48 8d 74 24 20       	lea    rsi,[rsp+0x20]
  3e9e45:	48 89 fb             	mov    rbx,rdi
  3e9e48:	48 89 c7             	mov    rdi,rax
  3e9e4b:	49 89 ce             	mov    r14,rcx
  3e9e4e:	e8 5d 4f ff ff       	call   3dedb0 <core::array::try_from_fn::<core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>, 4, <core::ops::try_trait::NeverShortCircuit<matcher_rs::search::simd::x86::vbmi::Bytes<false>>>::wrap_mut_1<usize, <matcher_rs::search::simd::x86::vbmi::Bytes<false> as matcher_rs::search::simd::Block>::partial<[[u8; 64]; 5]>::{closure#0}>::{closure#0}>>
  3e9e53:	4c 89 f2             	mov    rdx,r14
  3e9e56:	62 f1 fd 48 6f 44 24 	vmovdqa64 zmm0,ZMMWORD PTR [rsp+0x40]
  3e9e5d:	01 
  3e9e5e:	62 f1 fd 48 6f 4c 24 	vmovdqa64 zmm1,ZMMWORD PTR [rsp+0x80]
  3e9e65:	02 
  3e9e66:	62 f1 fd 48 6f 54 24 	vmovdqa64 zmm2,ZMMWORD PTR [rsp+0xc0]
  3e9e6d:	03 
  3e9e6e:	62 f1 fd 48 6f 5c 24 	vmovdqa64 zmm3,ZMMWORD PTR [rsp+0x100]
  3e9e75:	04 
  3e9e76:	62 f2 7d 48 79 25 80 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2a780]        # 14600 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x670>
  3e9e7d:	a7 c2 ff 
  3e9e80:	62 f2 75 48 04 ec    	vpmaddubsw zmm5,zmm1,zmm4
  3e9e86:	62 f1 fd 48 6f 35 b0 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2a7b0]        # 14640 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6b0>
  3e9e8d:	a7 c2 ff 
  3e9e90:	62 f1 75 48 d5 fe    	vpmullw zmm7,zmm1,zmm6
  3e9e96:	62 71 fd 48 6f 05 e0 	vmovdqa64 zmm8,ZMMWORD PTR [rip+0xffffffffffc2a7e0]        # 14680 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6f0>
  3e9e9d:	a7 c2 ff 
  3e9ea0:	62 f2 3d 48 7d fd    	vpermt2b zmm7,zmm8,zmm5
  3e9ea6:	62 f1 45 48 fc e8    	vpaddb zmm5,zmm7,zmm0
  3e9eac:	62 f2 55 48 8d 2b    	vpermb zmm5,zmm5,ZMMWORD PTR [rbx]
  3e9eb2:	62 72 6d 48 04 cc    	vpmaddubsw zmm9,zmm2,zmm4
  3e9eb8:	62 71 6d 48 d5 d6    	vpmullw zmm10,zmm2,zmm6
  3e9ebe:	62 52 3d 48 7d d1    	vpermt2b zmm10,zmm8,zmm9
  3e9ec4:	62 f1 2d 48 fc c9    	vpaddb zmm1,zmm10,zmm1
  3e9eca:	62 f2 75 48 8d 4b 01 	vpermb zmm1,zmm1,ZMMWORD PTR [rbx+0x40]
  3e9ed1:	62 72 7d 48 04 cc    	vpmaddubsw zmm9,zmm0,zmm4
  3e9ed7:	62 f1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm6
  3e9edd:	62 d2 3d 48 7d c1    	vpermt2b zmm0,zmm8,zmm9
  3e9ee3:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e9ee9:	62 f2 7d 48 8d 43 02 	vpermb zmm0,zmm0,ZMMWORD PTR [rbx+0x80]
  3e9ef0:	62 f3 f5 48 25 c5 80 	vpternlogq zmm0,zmm1,zmm5,0x80
  3e9ef7:	62 f2 65 48 04 cc    	vpmaddubsw zmm1,zmm3,zmm4
  3e9efd:	62 f1 65 48 d5 e6    	vpmullw zmm4,zmm3,zmm6
  3e9f03:	62 f2 3d 48 7d e1    	vpermt2b zmm4,zmm8,zmm1
  3e9f09:	62 f1 5d 48 fc ca    	vpaddb zmm1,zmm4,zmm2
  3e9f0f:	62 f2 75 48 8d 4b 03 	vpermb zmm1,zmm1,ZMMWORD PTR [rbx+0xc0]
  3e9f16:	62 f1 65 48 fc d7    	vpaddb zmm2,zmm3,zmm7
  3e9f1c:	62 f2 6d 48 8d 53 04 	vpermb zmm2,zmm2,ZMMWORD PTR [rbx+0x100]
  3e9f23:	62 f3 fd 48 25 d1 80 	vpternlogq zmm2,zmm0,zmm1,0x80
  3e9f2a:	c4 e1 f8 90 44 24 10 	kmovq  k0,QWORD PTR [rsp+0x10]
  3e9f31:	62 f2 6d 48 26 ca    	vptestmb k1,zmm2,zmm2
  3e9f37:	31 c0                	xor    eax,eax
  3e9f39:	c4 e1 f8 99 c1       	ktestq k0,k1
  3e9f3e:	0f 95 c0             	setne  al
  3e9f41:	e9 31 02 00 00       	jmp    3ea177 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3a7>
  3e9f46:	62 f1 fe 48 6f 3f    	vmovdqu64 zmm7,ZMMWORD PTR [rdi]
  3e9f4c:	62 f1 fe 48 6f 5f 01 	vmovdqu64 zmm3,ZMMWORD PTR [rdi+0x40]
  3e9f53:	62 f1 fe 48 6f 57 02 	vmovdqu64 zmm2,ZMMWORD PTR [rdi+0x80]
  3e9f5a:	62 f1 fe 48 6f 4f 03 	vmovdqu64 zmm1,ZMMWORD PTR [rdi+0xc0]
  3e9f61:	62 f1 fe 48 6f 47 04 	vmovdqu64 zmm0,ZMMWORD PTR [rdi+0x100]
  3e9f68:	49 8d 48 bd          	lea    rcx,[r8-0x43]
  3e9f6c:	48 89 ca             	mov    rdx,rcx
  3e9f6f:	48 83 e2 c0          	and    rdx,0xffffffffffffffc0
  3e9f73:	48 83 c2 40          	add    rdx,0x40
  3e9f77:	bf 43 00 00 00       	mov    edi,0x43
  3e9f7c:	62 f2 7d 48 79 2d 7a 	vpbroadcastw zmm5,WORD PTR [rip+0xffffffffffc2a67a]        # 14600 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x670>
  3e9f83:	a6 c2 ff 
  3e9f86:	62 f1 fd 48 6f 35 b0 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2a6b0]        # 14640 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6b0>
  3e9f8d:	a6 c2 ff 
  3e9f90:	62 f1 fd 48 6f 25 e6 	vmovdqa64 zmm4,ZMMWORD PTR [rip+0xffffffffffc2a6e6]        # 14680 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6f0>
  3e9f97:	a6 c2 ff 
  3e9f9a:	b8 01 00 00 00       	mov    eax,0x1
  3e9f9f:	90                   	nop
  3e9fa0:	62 71 fe 48 6f 84 3e 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+rdi*1-0x43]
  3e9fa7:	bd ff ff ff 
  3e9fab:	62 71 fe 48 6f 8c 3e 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+rdi*1-0x42]
  3e9fb2:	be ff ff ff 
  3e9fb6:	62 71 fe 48 6f 94 3e 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+rdi*1-0x41]
  3e9fbd:	bf ff ff ff 
  3e9fc1:	62 71 fe 48 6f 5c 3e 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+rdi*1-0x40]
  3e9fc8:	ff 
  3e9fc9:	62 72 35 48 04 e5    	vpmaddubsw zmm12,zmm9,zmm5
  3e9fcf:	62 71 35 48 d5 ee    	vpmullw zmm13,zmm9,zmm6
  3e9fd5:	62 52 5d 48 7d ec    	vpermt2b zmm13,zmm4,zmm12
  3e9fdb:	62 51 15 48 fc e0    	vpaddb zmm12,zmm13,zmm8
  3e9fe1:	62 72 1d 48 8d e7    	vpermb zmm12,zmm12,zmm7
  3e9fe7:	62 72 2d 48 04 f5    	vpmaddubsw zmm14,zmm10,zmm5
  3e9fed:	62 71 2d 48 d5 fe    	vpmullw zmm15,zmm10,zmm6
  3e9ff3:	62 52 5d 48 7d fe    	vpermt2b zmm15,zmm4,zmm14
  3e9ff9:	62 51 05 48 fc c9    	vpaddb zmm9,zmm15,zmm9
  3e9fff:	62 72 35 48 8d cb    	vpermb zmm9,zmm9,zmm3
  3ea005:	62 51 b5 48 db cc    	vpandq zmm9,zmm9,zmm12
  3ea00b:	62 72 3d 48 04 e5    	vpmaddubsw zmm12,zmm8,zmm5
  3ea011:	62 71 3d 48 d5 c6    	vpmullw zmm8,zmm8,zmm6
  3ea017:	62 52 5d 48 7d c4    	vpermt2b zmm8,zmm4,zmm12
  3ea01d:	62 51 2d 48 fc c0    	vpaddb zmm8,zmm10,zmm8
  3ea023:	62 72 3d 48 8d c2    	vpermb zmm8,zmm8,zmm2
  3ea029:	62 72 25 48 04 e5    	vpmaddubsw zmm12,zmm11,zmm5
  3ea02f:	62 71 25 48 d5 f6    	vpmullw zmm14,zmm11,zmm6
  3ea035:	62 52 5d 48 7d f4    	vpermt2b zmm14,zmm4,zmm12
  3ea03b:	62 51 0d 48 fc d2    	vpaddb zmm10,zmm14,zmm10
  3ea041:	62 72 2d 48 8d d1    	vpermb zmm10,zmm10,zmm1
  3ea047:	62 53 b5 48 25 d0 80 	vpternlogq zmm10,zmm9,zmm8,0x80
  3ea04e:	62 51 25 48 fc c5    	vpaddb zmm8,zmm11,zmm13
  3ea054:	62 72 3d 48 8d c0    	vpermb zmm8,zmm8,zmm0
  3ea05a:	62 d2 2d 48 27 c0    	vptestmd k0,zmm10,zmm8
  3ea060:	c5 f8 98 c0          	kortestw k0,k0
  3ea064:	0f 85 19 01 00 00    	jne    3ea183 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3b3>
  3ea06a:	48 83 c7 40          	add    rdi,0x40
  3ea06e:	4c 39 c7             	cmp    rdi,r8
  3ea071:	0f 86 29 ff ff ff    	jbe    3e9fa0 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x1d0>
  3ea077:	48 8d 7a 03          	lea    rdi,[rdx+0x3]
  3ea07b:	4c 39 c7             	cmp    rdi,r8
  3ea07e:	0f 83 03 01 00 00    	jae    3ea187 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3b7>
  3ea084:	62 31 fe 48 6f 84 06 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+r8*1-0x43]
  3ea08b:	bd ff ff ff 
  3ea08f:	62 31 fe 48 6f 8c 06 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+r8*1-0x42]
  3ea096:	be ff ff ff 
  3ea09a:	62 31 fe 48 6f 94 06 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+r8*1-0x41]
  3ea0a1:	bf ff ff ff 
  3ea0a5:	62 31 fe 48 6f 5c 06 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+r8*1-0x40]
  3ea0ac:	ff 
  3ea0ad:	62 72 35 48 04 e5    	vpmaddubsw zmm12,zmm9,zmm5
  3ea0b3:	62 71 35 48 d5 ee    	vpmullw zmm13,zmm9,zmm6
  3ea0b9:	62 52 5d 48 7d ec    	vpermt2b zmm13,zmm4,zmm12
  3ea0bf:	62 51 15 48 fc e0    	vpaddb zmm12,zmm13,zmm8
  3ea0c5:	62 f2 1d 48 8d ff    	vpermb zmm7,zmm12,zmm7
  3ea0cb:	62 72 2d 48 04 e5    	vpmaddubsw zmm12,zmm10,zmm5
  3ea0d1:	62 71 2d 48 d5 f6    	vpmullw zmm14,zmm10,zmm6
  3ea0d7:	62 52 5d 48 7d f4    	vpermt2b zmm14,zmm4,zmm12
  3ea0dd:	62 51 0d 48 fc c9    	vpaddb zmm9,zmm14,zmm9
  3ea0e3:	62 f2 35 48 8d db    	vpermb zmm3,zmm9,zmm3
  3ea0e9:	62 f1 e5 48 db df    	vpandq zmm3,zmm3,zmm7
  3ea0ef:	62 f2 3d 48 04 fd    	vpmaddubsw zmm7,zmm8,zmm5
  3ea0f5:	62 71 3d 48 d5 c6    	vpmullw zmm8,zmm8,zmm6
  3ea0fb:	62 72 5d 48 7d c7    	vpermt2b zmm8,zmm4,zmm7
  3ea101:	62 d1 2d 48 fc f8    	vpaddb zmm7,zmm10,zmm8
  3ea107:	62 f2 45 48 8d d2    	vpermb zmm2,zmm7,zmm2
  3ea10d:	62 f2 25 48 04 ed    	vpmaddubsw zmm5,zmm11,zmm5
  3ea113:	62 f1 25 48 d5 f6    	vpmullw zmm6,zmm11,zmm6
  3ea119:	62 f2 5d 48 7d f5    	vpermt2b zmm6,zmm4,zmm5
  3ea11f:	62 d1 4d 48 fc e2    	vpaddb zmm4,zmm6,zmm10
  3ea125:	62 f2 5d 48 8d c9    	vpermb zmm1,zmm4,zmm1
  3ea12b:	62 f3 e5 48 25 ca 80 	vpternlogq zmm1,zmm3,zmm2,0x80
  3ea132:	62 d1 25 48 fc d5    	vpaddb zmm2,zmm11,zmm13
  3ea138:	62 f2 6d 48 8d c0    	vpermb zmm0,zmm2,zmm0
  3ea13e:	62 f2 75 48 26 c0    	vptestmb k0,zmm1,zmm0
  3ea144:	c4 e1 f8 98 c0       	kortestq k0,k0
  3ea149:	74 1b                	je     3ea166 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x396>
  3ea14b:	c4 e1 fb 93 f0       	kmovq  rsi,k0
  3ea150:	f3 48 0f bc fe       	tzcnt  rdi,rsi
  3ea155:	48 01 cf             	add    rdi,rcx
  3ea158:	48 39 d7             	cmp    rdi,rdx
  3ea15b:	73 26                	jae    3ea183 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x3b3>
  3ea15d:	48 8d 7e ff          	lea    rdi,[rsi-0x1]
  3ea161:	48 21 fe             	and    rsi,rdi
  3ea164:	75 ea                	jne    3ea150 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x380>
  3ea166:	49 83 c0 fd          	add    r8,0xfffffffffffffffd
  3ea16a:	31 c0                	xor    eax,eax
  3ea16c:	4c 89 c2             	mov    rdx,r8
  3ea16f:	c5 f8 77             	vzeroupper
  3ea172:	c3                   	ret
  3ea173:	31 d2                	xor    edx,edx
  3ea175:	31 c0                	xor    eax,eax
  3ea177:	48 8d 65 f0          	lea    rsp,[rbp-0x10]
  3ea17b:	5b                   	pop    rbx
  3ea17c:	41 5e                	pop    r14
  3ea17e:	5d                   	pop    rbp
  3ea17f:	c5 f8 77             	vzeroupper
  3ea182:	c3                   	ret
  3ea183:	c5 f8 77             	vzeroupper
  3ea186:	c3                   	ret
  3ea187:	31 c0                	xor    eax,eax
  3ea189:	c5 f8 77             	vzeroupper
  3ea18c:	c3                   	ret
  3ea18d:	cc                   	int3
  3ea18e:	cc                   	int3
  3ea18f:	cc                   	int3

