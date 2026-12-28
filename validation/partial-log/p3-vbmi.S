00000000003e8280 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>>:
  3e8280:	55                   	push   rbp
  3e8281:	41 57                	push   r15
  3e8283:	41 56                	push   r14
  3e8285:	41 55                	push   r13
  3e8287:	41 54                	push   r12
  3e8289:	53                   	push   rbx
  3e828a:	48 81 ec 88 01 00 00 	sub    rsp,0x188
  3e8291:	4d 89 c7             	mov    r15,r8
  3e8294:	49 89 fe             	mov    r14,rdi
  3e8297:	48 83 f9 43          	cmp    rcx,0x43
  3e829b:	0f 83 42 01 00 00    	jae    3e83e3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x163>
  3e82a1:	48 83 c1 fd          	add    rcx,0xfffffffffffffffd
  3e82a5:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e82ac:	49 89 cc             	mov    r12,rcx
  3e82af:	48 d3 e0             	shl    rax,cl
  3e82b2:	48 f7 d0             	not    rax
  3e82b5:	c4 e1 fb 92 c8       	kmovq  k1,rax
  3e82ba:	62 f1 7f c9 6f 02    	vmovdqu8 zmm0{k1}{z},ZMMWORD PTR [rdx]
  3e82c0:	62 f1 7f c9 6f 8a 01 	vmovdqu8 zmm1{k1}{z},ZMMWORD PTR [rdx+0x1]
  3e82c7:	00 00 00 
  3e82ca:	62 f1 7f c9 6f 92 02 	vmovdqu8 zmm2{k1}{z},ZMMWORD PTR [rdx+0x2]
  3e82d1:	00 00 00 
  3e82d4:	62 f1 7f c9 6f 9a 03 	vmovdqu8 zmm3{k1}{z},ZMMWORD PTR [rdx+0x3]
  3e82db:	00 00 00 
  3e82de:	62 f2 7d 48 79 25 18 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2c018]        # 14300 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3d0>
  3e82e5:	c0 c2 ff 
  3e82e8:	62 f2 75 48 04 ec    	vpmaddubsw zmm5,zmm1,zmm4
  3e82ee:	62 f1 fd 48 6f 35 48 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2c048]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x410>
  3e82f5:	c0 c2 ff 
  3e82f8:	62 f1 75 48 d5 fe    	vpmullw zmm7,zmm1,zmm6
  3e82fe:	62 71 fd 48 6f 05 78 	vmovdqa64 zmm8,ZMMWORD PTR [rip+0xffffffffffc2c078]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x450>
  3e8305:	c0 c2 ff 
  3e8308:	62 f2 3d 48 7d fd    	vpermt2b zmm7,zmm8,zmm5
  3e830e:	62 f1 45 48 fc e8    	vpaddb zmm5,zmm7,zmm0
  3e8314:	62 f2 55 48 8d 2e    	vpermb zmm5,zmm5,ZMMWORD PTR [rsi]
  3e831a:	62 72 6d 48 04 cc    	vpmaddubsw zmm9,zmm2,zmm4
  3e8320:	62 71 6d 48 d5 d6    	vpmullw zmm10,zmm2,zmm6
  3e8326:	62 52 3d 48 7d d1    	vpermt2b zmm10,zmm8,zmm9
  3e832c:	62 f1 2d 48 fc c9    	vpaddb zmm1,zmm10,zmm1
  3e8332:	62 f2 75 48 8d 4e 01 	vpermb zmm1,zmm1,ZMMWORD PTR [rsi+0x40]
  3e8339:	62 72 7d 48 04 cc    	vpmaddubsw zmm9,zmm0,zmm4
  3e833f:	62 f1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm6
  3e8345:	62 d2 3d 48 7d c1    	vpermt2b zmm0,zmm8,zmm9
  3e834b:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8351:	62 f2 7d 48 8d 46 02 	vpermb zmm0,zmm0,ZMMWORD PTR [rsi+0x80]
  3e8358:	62 f2 65 48 04 e4    	vpmaddubsw zmm4,zmm3,zmm4
  3e835e:	62 f1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm6
  3e8364:	62 f2 3d 48 7d f4    	vpermt2b zmm6,zmm8,zmm4
  3e836a:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8370:	62 f2 6d 48 8d 56 03 	vpermb zmm2,zmm2,ZMMWORD PTR [rsi+0xc0]
  3e8377:	62 f1 65 48 fc df    	vpaddb zmm3,zmm3,zmm7
  3e837d:	62 f2 65 48 8d 5e 04 	vpermb zmm3,zmm3,ZMMWORD PTR [rsi+0x100]
  3e8384:	62 f3 f5 48 25 c5 80 	vpternlogq zmm0,zmm1,zmm5,0x80
  3e838b:	62 f3 fd 48 25 da 80 	vpternlogq zmm3,zmm0,zmm2,0x80
  3e8392:	62 f2 65 48 26 c3    	vptestmb k0,zmm3,zmm3
  3e8398:	c4 e1 f8 99 c8       	ktestq k1,k0
  3e839d:	74 34                	je     3e83d3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x153>
  3e839f:	c4 e1 f4 41 c0       	kandq  k0,k1,k0
  3e83a4:	c4 e1 fb 93 d8       	kmovq  rbx,k0
  3e83a9:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  3e83b0:	f3 48 0f bc f3       	tzcnt  rsi,rbx
  3e83b5:	4c 89 ff             	mov    rdi,r15
  3e83b8:	c5 f8 77             	vzeroupper
  3e83bb:	e8 30 8c 01 00       	call   400ff0 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>
  3e83c0:	48 83 f8 02          	cmp    rax,0x2
  3e83c4:	0f 85 10 03 00 00    	jne    3e86da <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x45a>
  3e83ca:	48 8d 43 ff          	lea    rax,[rbx-0x1]
  3e83ce:	48 21 c3             	and    rbx,rax
  3e83d1:	75 dd                	jne    3e83b0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x130>
  3e83d3:	4d 89 66 08          	mov    QWORD PTR [r14+0x8],r12
  3e83d7:	49 c7 06 02 00 00 00 	mov    QWORD PTR [r14],0x2
  3e83de:	e9 10 03 00 00       	jmp    3e86f3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x473>
  3e83e3:	4c 89 34 24          	mov    QWORD PTR [rsp],r14
  3e83e7:	62 f1 fe 48 6f 3e    	vmovdqu64 zmm7,ZMMWORD PTR [rsi]
  3e83ed:	62 71 fe 48 6f 5e 01 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+0x40]
  3e83f4:	62 71 fe 48 6f 56 02 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+0x80]
  3e83fb:	62 71 fe 48 6f 4e 03 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+0xc0]
  3e8402:	62 71 fe 48 6f 46 04 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+0x100]
  3e8409:	4d 8b 37             	mov    r14,QWORD PTR [r15]
  3e840c:	4d 8b 67 08          	mov    r12,QWORD PTR [r15+0x8]
  3e8410:	49 8b 47 30          	mov    rax,QWORD PTR [r15+0x30]
  3e8414:	48 89 44 24 10       	mov    QWORD PTR [rsp+0x10],rax
  3e8419:	49 8b 47 28          	mov    rax,QWORD PTR [r15+0x28]
  3e841d:	48 89 44 24 38       	mov    QWORD PTR [rsp+0x38],rax
  3e8422:	49 8b 47 20          	mov    rax,QWORD PTR [r15+0x20]
  3e8426:	48 89 44 24 18       	mov    QWORD PTR [rsp+0x18],rax
  3e842b:	49 8b 47 38          	mov    rax,QWORD PTR [r15+0x38]
  3e842f:	48 89 44 24 30       	mov    QWORD PTR [rsp+0x30],rax
  3e8434:	4c 89 7c 24 08       	mov    QWORD PTR [rsp+0x8],r15
  3e8439:	49 8b 5f 40          	mov    rbx,QWORD PTR [r15+0x40]
  3e843d:	45 31 ed             	xor    r13d,r13d
  3e8440:	62 f2 7d 48 79 25 b6 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2beb6]        # 14300 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3d0>
  3e8447:	be c2 ff 
  3e844a:	62 f1 fd 48 6f 2d ec 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2beec]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x410>
  3e8451:	be c2 ff 
  3e8454:	62 f1 fd 48 6f 35 22 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bf22]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x450>
  3e845b:	bf c2 ff 
  3e845e:	48 89 4c 24 28       	mov    QWORD PTR [rsp+0x28],rcx
  3e8463:	62 71 fe 48 7f 44 24 	vmovdqu64 ZMMWORD PTR [rsp+0x140],zmm8
  3e846a:	05 
  3e846b:	62 71 fe 48 7f 4c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x100],zmm9
  3e8472:	04 
  3e8473:	48 89 54 24 20       	mov    QWORD PTR [rsp+0x20],rdx
  3e8478:	62 71 fe 48 7f 54 24 	vmovdqu64 ZMMWORD PTR [rsp+0xc0],zmm10
  3e847f:	03 
  3e8480:	62 71 fe 48 7f 5c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x80],zmm11
  3e8487:	02 
  3e8488:	62 f1 fe 48 7f 7c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x40],zmm7
  3e848f:	01 
  3e8490:	eb 55                	jmp    3e84e7 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x267>
  3e8492:	66 66 66 66 66 2e 0f 	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e8499:	1f 84 00 00 00 00 00 
  3e84a0:	4d 8d 7d 40          	lea    r15,[r13+0x40]
  3e84a4:	49 81 c5 83 00 00 00 	add    r13,0x83
  3e84ab:	48 8b 4c 24 28       	mov    rcx,QWORD PTR [rsp+0x28]
  3e84b0:	49 39 cd             	cmp    r13,rcx
  3e84b3:	4d 89 fd             	mov    r13,r15
  3e84b6:	48 8b 54 24 20       	mov    rdx,QWORD PTR [rsp+0x20]
  3e84bb:	62 f1 fd 48 6f 35 bb 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bebb]        # 14380 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x450>
  3e84c2:	be c2 ff 
  3e84c5:	62 f1 fe 48 6f 7c 24 	vmovdqu64 zmm7,ZMMWORD PTR [rsp+0x40]
  3e84cc:	01 
  3e84cd:	62 f2 7d 48 79 25 29 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2be29]        # 14300 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x3d0>
  3e84d4:	be c2 ff 
  3e84d7:	62 f1 fd 48 6f 2d 5f 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2be5f]        # 14340 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x410>
  3e84de:	be c2 ff 
  3e84e1:	0f 87 26 02 00 00    	ja     3e870d <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x48d>
  3e84e7:	62 b1 fe 48 6f 04 2a 	vmovdqu64 zmm0,ZMMWORD PTR [rdx+r13*1]
  3e84ee:	62 b1 fe 48 6f 8c 2a 	vmovdqu64 zmm1,ZMMWORD PTR [rdx+r13*1+0x1]
  3e84f5:	01 00 00 00 
  3e84f9:	62 b1 fe 48 6f 94 2a 	vmovdqu64 zmm2,ZMMWORD PTR [rdx+r13*1+0x2]
  3e8500:	02 00 00 00 
  3e8504:	62 b1 fe 48 6f 9c 2a 	vmovdqu64 zmm3,ZMMWORD PTR [rdx+r13*1+0x3]
  3e850b:	03 00 00 00 
  3e850f:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8515:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e851b:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8521:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8527:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e852d:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8533:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8539:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e853f:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8545:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e854b:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8551:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e8557:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e855d:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8563:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e8569:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e856f:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e8575:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e857b:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e8581:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e8587:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e858d:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e8593:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8599:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e859f:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e85a6:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e85ac:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e85b2:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e85b8:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e85bd:	0f 84 dd fe ff ff    	je     3e84a0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x220>
  3e85c3:	c4 e1 fb 93 e8       	kmovq  rbp,k0
  3e85c8:	0f 1f 84 00 00 00 00 	nop    DWORD PTR [rax+rax*1+0x0]
  3e85cf:	00 
  3e85d0:	f3 4c 0f bc fd       	tzcnt  r15,rbp
  3e85d5:	4d 09 ef             	or     r15,r13
  3e85d8:	49 8b 06             	mov    rax,QWORD PTR [r14]
  3e85db:	4c 39 f8             	cmp    rax,r15
  3e85de:	49 0f 46 c7          	cmovbe rax,r15
  3e85e2:	48 83 c0 0c          	add    rax,0xc
  3e85e6:	49 89 06             	mov    QWORD PTR [r14],rax
  3e85e9:	49 8b 0c 24          	mov    rcx,QWORD PTR [r12]
  3e85ed:	4c 01 f9             	add    rcx,r15
  3e85f0:	48 39 c8             	cmp    rax,rcx
  3e85f3:	0f 87 90 00 00 00    	ja     3e8689 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x409>
  3e85f9:	48 8b 54 24 10       	mov    rdx,QWORD PTR [rsp+0x10]
  3e85fe:	4c 29 fa             	sub    rdx,r15
  3e8601:	0f 82 5a 02 00 00    	jb     3e8861 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5e1>
  3e8607:	48 83 fa 03          	cmp    rdx,0x3
  3e860b:	0f 86 6b 02 00 00    	jbe    3e887c <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5fc>
  3e8611:	48 8b 44 24 38       	mov    rax,QWORD PTR [rsp+0x38]
  3e8616:	42 8b 14 38          	mov    edx,DWORD PTR [rax+r15*1]
  3e861a:	69 c2 00 b9 79 37    	imul   eax,edx,0x3779b900
  3e8620:	48 8b 4c 24 18       	mov    rcx,QWORD PTR [rsp+0x18]
  3e8625:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e8628:	c1 e8 13             	shr    eax,0x13
  3e862b:	8b 04 c1             	mov    eax,DWORD PTR [rcx+rax*8]
  3e862e:	89 d1                	mov    ecx,edx
  3e8630:	c1 e9 18             	shr    ecx,0x18
  3e8633:	0f a3 c8             	bt     eax,ecx
  3e8636:	73 39                	jae    3e8671 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x3f1>
  3e8638:	48 8b 7c 24 30       	mov    rdi,QWORD PTR [rsp+0x30]
  3e863d:	4c 89 fe             	mov    rsi,r15
  3e8640:	48 89 d9             	mov    rcx,rbx
  3e8643:	c5 f8 77             	vzeroupper
  3e8646:	e8 15 86 01 00       	call   400c60 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#0}>
  3e864b:	62 71 fe 48 6f 5c 24 	vmovdqu64 zmm11,ZMMWORD PTR [rsp+0x80]
  3e8652:	02 
  3e8653:	62 71 fe 48 6f 54 24 	vmovdqu64 zmm10,ZMMWORD PTR [rsp+0xc0]
  3e865a:	03 
  3e865b:	62 71 fe 48 6f 4c 24 	vmovdqu64 zmm9,ZMMWORD PTR [rsp+0x100]
  3e8662:	04 
  3e8663:	62 71 fe 48 6f 44 24 	vmovdqu64 zmm8,ZMMWORD PTR [rsp+0x140]
  3e866a:	05 
  3e866b:	48 83 f8 01          	cmp    rax,0x1
  3e866f:	74 72                	je     3e86e3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x463>
  3e8671:	48 83 3b ff          	cmp    QWORD PTR [rbx],0xffffffffffffffff
  3e8675:	75 59                	jne    3e86d0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x450>
  3e8677:	48 8d 45 ff          	lea    rax,[rbp-0x1]
  3e867b:	48 21 c5             	and    rbp,rax
  3e867e:	0f 85 4c ff ff ff    	jne    3e85d0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x350>
  3e8684:	e9 17 fe ff ff       	jmp    3e84a0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x220>
  3e8689:	48 8b 74 24 08       	mov    rsi,QWORD PTR [rsp+0x8]
  3e868e:	48 8b 56 18          	mov    rdx,QWORD PTR [rsi+0x18]
  3e8692:	31 c9                	xor    ecx,ecx
  3e8694:	48 8b 44 24 18       	mov    rax,QWORD PTR [rsp+0x18]
  3e8699:	4c 2b 78 20          	sub    r15,QWORD PTR [rax+0x20]
  3e869d:	49 0f 43 cf          	cmovae rcx,r15
  3e86a1:	b8 01 00 00 00       	mov    eax,0x1
  3e86a6:	48 39 d1             	cmp    rcx,rdx
  3e86a9:	73 3d                	jae    3e86e8 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x468>
  3e86ab:	48 8b 76 10          	mov    rsi,QWORD PTR [rsi+0x10]
  3e86af:	48 8b 3c 24          	mov    rdi,QWORD PTR [rsp]
  3e86b3:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e86ba:	84 00 00 00 00 00 
  3e86c0:	80 3c 0e bf          	cmp    BYTE PTR [rsi+rcx*1],0xbf
  3e86c4:	7f 42                	jg     3e8708 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x488>
  3e86c6:	48 ff c1             	inc    rcx
  3e86c9:	48 39 d1             	cmp    rcx,rdx
  3e86cc:	72 f2                	jb     3e86c0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x440>
  3e86ce:	eb 1c                	jmp    3e86ec <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x46c>
  3e86d0:	49 ff c7             	inc    r15
  3e86d3:	31 c0                	xor    eax,eax
  3e86d5:	4c 89 fa             	mov    rdx,r15
  3e86d8:	eb 0e                	jmp    3e86e8 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x468>
  3e86da:	49 89 06             	mov    QWORD PTR [r14],rax
  3e86dd:	49 89 56 08          	mov    QWORD PTR [r14+0x8],rdx
  3e86e1:	eb 10                	jmp    3e86f3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x473>
  3e86e3:	b8 01 00 00 00       	mov    eax,0x1
  3e86e8:	48 8b 3c 24          	mov    rdi,QWORD PTR [rsp]
  3e86ec:	48 89 07             	mov    QWORD PTR [rdi],rax
  3e86ef:	48 89 57 08          	mov    QWORD PTR [rdi+0x8],rdx
  3e86f3:	48 81 c4 88 01 00 00 	add    rsp,0x188
  3e86fa:	5b                   	pop    rbx
  3e86fb:	41 5c                	pop    r12
  3e86fd:	41 5d                	pop    r13
  3e86ff:	41 5e                	pop    r14
  3e8701:	41 5f                	pop    r15
  3e8703:	5d                   	pop    rbp
  3e8704:	c5 f8 77             	vzeroupper
  3e8707:	c3                   	ret
  3e8708:	48 89 ca             	mov    rdx,rcx
  3e870b:	eb df                	jmp    3e86ec <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x46c>
  3e870d:	49 8d 47 03          	lea    rax,[r15+0x3]
  3e8711:	48 39 c8             	cmp    rax,rcx
  3e8714:	0f 83 28 01 00 00    	jae    3e8842 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5c2>
  3e871a:	62 f1 fe 48 6f 84 0a 	vmovdqu64 zmm0,ZMMWORD PTR [rdx+rcx*1-0x43]
  3e8721:	bd ff ff ff 
  3e8725:	62 f1 fe 48 6f 8c 0a 	vmovdqu64 zmm1,ZMMWORD PTR [rdx+rcx*1-0x42]
  3e872c:	be ff ff ff 
  3e8730:	62 f1 fe 48 6f 94 0a 	vmovdqu64 zmm2,ZMMWORD PTR [rdx+rcx*1-0x41]
  3e8737:	bf ff ff ff 
  3e873b:	62 f1 fe 48 6f 5c 0a 	vmovdqu64 zmm3,ZMMWORD PTR [rdx+rcx*1-0x40]
  3e8742:	ff 
  3e8743:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8749:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e874f:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8755:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e875b:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e8761:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8767:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e876d:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e8773:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8779:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e877f:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8785:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e878b:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e8791:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8797:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e879d:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e87a3:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e87a9:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e87af:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e87b5:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e87bb:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e87c1:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e87c7:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e87cd:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e87d3:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e87da:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e87e0:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e87e6:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e87ec:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e87f1:	4c 8b 24 24          	mov    r12,QWORD PTR [rsp]
  3e87f5:	4c 8b 6c 24 08       	mov    r13,QWORD PTR [rsp+0x8]
  3e87fa:	74 4c                	je     3e8848 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5c8>
  3e87fc:	48 8d 59 bd          	lea    rbx,[rcx-0x43]
  3e8800:	c4 61 fb 93 f0       	kmovq  r14,k0
  3e8805:	eb 09                	jmp    3e8810 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x590>
  3e8807:	49 8d 46 ff          	lea    rax,[r14-0x1]
  3e880b:	49 21 c6             	and    r14,rax
  3e880e:	74 38                	je     3e8848 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5c8>
  3e8810:	f3 49 0f bc f6       	tzcnt  rsi,r14
  3e8815:	48 01 de             	add    rsi,rbx
  3e8818:	4c 39 fe             	cmp    rsi,r15
  3e881b:	72 ea                	jb     3e8807 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x587>
  3e881d:	4c 89 ef             	mov    rdi,r13
  3e8820:	48 89 cd             	mov    rbp,rcx
  3e8823:	c5 f8 77             	vzeroupper
  3e8826:	e8 c5 87 01 00       	call   400ff0 <<matcher_rs::search::window::Windows>::bounded::<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>
  3e882b:	48 89 e9             	mov    rcx,rbp
  3e882e:	48 83 f8 02          	cmp    rax,0x2
  3e8832:	74 d3                	je     3e8807 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x587>
  3e8834:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e8838:	49 89 54 24 08       	mov    QWORD PTR [r12+0x8],rdx
  3e883d:	e9 b1 fe ff ff       	jmp    3e86f3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x473>
  3e8842:	4c 8b 24 24          	mov    r12,QWORD PTR [rsp]
  3e8846:	eb 07                	jmp    3e884f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x5cf>
  3e8848:	48 83 c1 fd          	add    rcx,0xfffffffffffffffd
  3e884c:	49 89 cf             	mov    r15,rcx
  3e884f:	4d 89 7c 24 08       	mov    QWORD PTR [r12+0x8],r15
  3e8854:	49 c7 04 24 02 00 00 	mov    QWORD PTR [r12],0x2
  3e885b:	00 
  3e885c:	e9 92 fe ff ff       	jmp    3e86f3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<<matcher_rs::search::window::Windows>::first::{closure#1}>::{closure#1}>+0x473>
  3e8861:	48 8d 0d a0 7b 10 00 	lea    rcx,[rip+0x107ba0]        # 4f0408 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.7859893798099400592+0x1ba8>
  3e8868:	4c 89 ff             	mov    rdi,r15
  3e886b:	48 8b 54 24 10       	mov    rdx,QWORD PTR [rsp+0x10]
  3e8870:	48 89 d6             	mov    rsi,rdx
  3e8873:	c5 f8 77             	vzeroupper
  3e8876:	ff 15 94 e3 10 00    	call   QWORD PTR [rip+0x10e394]        # 4f6c10 <_DYNAMIC+0x280>
  3e887c:	48 8d 0d ed a6 10 00 	lea    rcx,[rip+0x10a6ed]        # 4f2f70 <matcher_rs::views::mapping::NORMALIZE+0x220>
  3e8883:	be 04 00 00 00       	mov    esi,0x4
  3e8888:	31 ff                	xor    edi,edi
  3e888a:	c5 f8 77             	vzeroupper
  3e888d:	ff 15 7d e3 10 00    	call   QWORD PTR [rip+0x10e37d]        # 4f6c10 <_DYNAMIC+0x280>
  3e8893:	cc                   	int3
  3e8894:	cc                   	int3
  3e8895:	cc                   	int3
  3e8896:	cc                   	int3
  3e8897:	cc                   	int3
  3e8898:	cc                   	int3
  3e8899:	cc                   	int3
  3e889a:	cc                   	int3
  3e889b:	cc                   	int3
  3e889c:	cc                   	int3
  3e889d:	cc                   	int3
  3e889e:	cc                   	int3
  3e889f:	cc                   	int3

00000000003e88a0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>>:
  3e88a0:	55                   	push   rbp
  3e88a1:	41 57                	push   r15
  3e88a3:	41 56                	push   r14
  3e88a5:	41 55                	push   r13
  3e88a7:	41 54                	push   r12
  3e88a9:	53                   	push   rbx
  3e88aa:	48 81 ec 88 01 00 00 	sub    rsp,0x188
  3e88b1:	4d 89 c7             	mov    r15,r8
  3e88b4:	49 89 fe             	mov    r14,rdi
  3e88b7:	48 83 f9 43          	cmp    rcx,0x43
  3e88bb:	0f 83 42 01 00 00    	jae    3e8a03 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x163>
  3e88c1:	48 83 c1 fd          	add    rcx,0xfffffffffffffffd
  3e88c5:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e88cc:	49 89 cc             	mov    r12,rcx
  3e88cf:	48 d3 e0             	shl    rax,cl
  3e88d2:	48 f7 d0             	not    rax
  3e88d5:	c4 e1 fb 92 c8       	kmovq  k1,rax
  3e88da:	62 f1 7f c9 6f 02    	vmovdqu8 zmm0{k1}{z},ZMMWORD PTR [rdx]
  3e88e0:	62 f1 7f c9 6f 8a 01 	vmovdqu8 zmm1{k1}{z},ZMMWORD PTR [rdx+0x1]
  3e88e7:	00 00 00 
  3e88ea:	62 f1 7f c9 6f 92 02 	vmovdqu8 zmm2{k1}{z},ZMMWORD PTR [rdx+0x2]
  3e88f1:	00 00 00 
  3e88f4:	62 f1 7f c9 6f 9a 03 	vmovdqu8 zmm3{k1}{z},ZMMWORD PTR [rdx+0x3]
  3e88fb:	00 00 00 
  3e88fe:	62 f2 7d 48 79 25 b8 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2bab8]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x490>
  3e8905:	ba c2 ff 
  3e8908:	62 f2 75 48 04 ec    	vpmaddubsw zmm5,zmm1,zmm4
  3e890e:	62 f1 fd 48 6f 35 e8 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2bae8]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4d0>
  3e8915:	ba c2 ff 
  3e8918:	62 f1 75 48 d5 fe    	vpmullw zmm7,zmm1,zmm6
  3e891e:	62 71 fd 48 6f 05 18 	vmovdqa64 zmm8,ZMMWORD PTR [rip+0xffffffffffc2bb18]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x510>
  3e8925:	bb c2 ff 
  3e8928:	62 f2 3d 48 7d fd    	vpermt2b zmm7,zmm8,zmm5
  3e892e:	62 f1 45 48 fc e8    	vpaddb zmm5,zmm7,zmm0
  3e8934:	62 f2 55 48 8d 2e    	vpermb zmm5,zmm5,ZMMWORD PTR [rsi]
  3e893a:	62 72 6d 48 04 cc    	vpmaddubsw zmm9,zmm2,zmm4
  3e8940:	62 71 6d 48 d5 d6    	vpmullw zmm10,zmm2,zmm6
  3e8946:	62 52 3d 48 7d d1    	vpermt2b zmm10,zmm8,zmm9
  3e894c:	62 f1 2d 48 fc c9    	vpaddb zmm1,zmm10,zmm1
  3e8952:	62 f2 75 48 8d 4e 01 	vpermb zmm1,zmm1,ZMMWORD PTR [rsi+0x40]
  3e8959:	62 72 7d 48 04 cc    	vpmaddubsw zmm9,zmm0,zmm4
  3e895f:	62 f1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm6
  3e8965:	62 d2 3d 48 7d c1    	vpermt2b zmm0,zmm8,zmm9
  3e896b:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8971:	62 f2 7d 48 8d 46 02 	vpermb zmm0,zmm0,ZMMWORD PTR [rsi+0x80]
  3e8978:	62 f2 65 48 04 e4    	vpmaddubsw zmm4,zmm3,zmm4
  3e897e:	62 f1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm6
  3e8984:	62 f2 3d 48 7d f4    	vpermt2b zmm6,zmm8,zmm4
  3e898a:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8990:	62 f2 6d 48 8d 56 03 	vpermb zmm2,zmm2,ZMMWORD PTR [rsi+0xc0]
  3e8997:	62 f1 65 48 fc df    	vpaddb zmm3,zmm3,zmm7
  3e899d:	62 f2 65 48 8d 5e 04 	vpermb zmm3,zmm3,ZMMWORD PTR [rsi+0x100]
  3e89a4:	62 f3 f5 48 25 c5 80 	vpternlogq zmm0,zmm1,zmm5,0x80
  3e89ab:	62 f3 fd 48 25 da 80 	vpternlogq zmm3,zmm0,zmm2,0x80
  3e89b2:	62 f2 65 48 26 c3    	vptestmb k0,zmm3,zmm3
  3e89b8:	c4 e1 f8 99 c8       	ktestq k1,k0
  3e89bd:	74 34                	je     3e89f3 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x153>
  3e89bf:	c4 e1 f4 41 c0       	kandq  k0,k1,k0
  3e89c4:	c4 e1 fb 93 d8       	kmovq  rbx,k0
  3e89c9:	0f 1f 80 00 00 00 00 	nop    DWORD PTR [rax+0x0]
  3e89d0:	f3 48 0f bc f3       	tzcnt  rsi,rbx
  3e89d5:	4c 89 ff             	mov    rdi,r15
  3e89d8:	c5 f8 77             	vzeroupper
  3e89db:	e8 10 8a 01 00       	call   4013f0 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>
  3e89e0:	48 83 f8 02          	cmp    rax,0x2
  3e89e4:	0f 85 10 03 00 00    	jne    3e8cfa <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x45a>
  3e89ea:	48 8d 43 ff          	lea    rax,[rbx-0x1]
  3e89ee:	48 21 c3             	and    rbx,rax
  3e89f1:	75 dd                	jne    3e89d0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x130>
  3e89f3:	4d 89 66 08          	mov    QWORD PTR [r14+0x8],r12
  3e89f7:	49 c7 06 02 00 00 00 	mov    QWORD PTR [r14],0x2
  3e89fe:	e9 10 03 00 00       	jmp    3e8d13 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x473>
  3e8a03:	4c 89 34 24          	mov    QWORD PTR [rsp],r14
  3e8a07:	62 f1 fe 48 6f 3e    	vmovdqu64 zmm7,ZMMWORD PTR [rsi]
  3e8a0d:	62 71 fe 48 6f 5e 01 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+0x40]
  3e8a14:	62 71 fe 48 6f 56 02 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+0x80]
  3e8a1b:	62 71 fe 48 6f 4e 03 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+0xc0]
  3e8a22:	62 71 fe 48 6f 46 04 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+0x100]
  3e8a29:	4d 8b 37             	mov    r14,QWORD PTR [r15]
  3e8a2c:	4d 8b 67 08          	mov    r12,QWORD PTR [r15+0x8]
  3e8a30:	49 8b 47 30          	mov    rax,QWORD PTR [r15+0x30]
  3e8a34:	48 89 44 24 10       	mov    QWORD PTR [rsp+0x10],rax
  3e8a39:	49 8b 47 28          	mov    rax,QWORD PTR [r15+0x28]
  3e8a3d:	48 89 44 24 38       	mov    QWORD PTR [rsp+0x38],rax
  3e8a42:	49 8b 47 20          	mov    rax,QWORD PTR [r15+0x20]
  3e8a46:	48 89 44 24 18       	mov    QWORD PTR [rsp+0x18],rax
  3e8a4b:	49 8b 47 38          	mov    rax,QWORD PTR [r15+0x38]
  3e8a4f:	48 89 44 24 30       	mov    QWORD PTR [rsp+0x30],rax
  3e8a54:	4c 89 7c 24 08       	mov    QWORD PTR [rsp+0x8],r15
  3e8a59:	49 8b 5f 40          	mov    rbx,QWORD PTR [r15+0x40]
  3e8a5d:	45 31 ed             	xor    r13d,r13d
  3e8a60:	62 f2 7d 48 79 25 56 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2b956]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x490>
  3e8a67:	b9 c2 ff 
  3e8a6a:	62 f1 fd 48 6f 2d 8c 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2b98c]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4d0>
  3e8a71:	b9 c2 ff 
  3e8a74:	62 f1 fd 48 6f 35 c2 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2b9c2]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x510>
  3e8a7b:	b9 c2 ff 
  3e8a7e:	48 89 4c 24 28       	mov    QWORD PTR [rsp+0x28],rcx
  3e8a83:	62 71 fe 48 7f 44 24 	vmovdqu64 ZMMWORD PTR [rsp+0x140],zmm8
  3e8a8a:	05 
  3e8a8b:	62 71 fe 48 7f 4c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x100],zmm9
  3e8a92:	04 
  3e8a93:	48 89 54 24 20       	mov    QWORD PTR [rsp+0x20],rdx
  3e8a98:	62 71 fe 48 7f 54 24 	vmovdqu64 ZMMWORD PTR [rsp+0xc0],zmm10
  3e8a9f:	03 
  3e8aa0:	62 71 fe 48 7f 5c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x80],zmm11
  3e8aa7:	02 
  3e8aa8:	62 f1 fe 48 7f 7c 24 	vmovdqu64 ZMMWORD PTR [rsp+0x40],zmm7
  3e8aaf:	01 
  3e8ab0:	eb 55                	jmp    3e8b07 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x267>
  3e8ab2:	66 66 66 66 66 2e 0f 	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e8ab9:	1f 84 00 00 00 00 00 
  3e8ac0:	4d 8d 7d 40          	lea    r15,[r13+0x40]
  3e8ac4:	49 81 c5 83 00 00 00 	add    r13,0x83
  3e8acb:	48 8b 4c 24 28       	mov    rcx,QWORD PTR [rsp+0x28]
  3e8ad0:	49 39 cd             	cmp    r13,rcx
  3e8ad3:	4d 89 fd             	mov    r13,r15
  3e8ad6:	48 8b 54 24 20       	mov    rdx,QWORD PTR [rsp+0x20]
  3e8adb:	62 f1 fd 48 6f 35 5b 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2b95b]        # 14440 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x510>
  3e8ae2:	b9 c2 ff 
  3e8ae5:	62 f1 fe 48 6f 7c 24 	vmovdqu64 zmm7,ZMMWORD PTR [rsp+0x40]
  3e8aec:	01 
  3e8aed:	62 f2 7d 48 79 25 c9 	vpbroadcastw zmm4,WORD PTR [rip+0xffffffffffc2b8c9]        # 143c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x490>
  3e8af4:	b8 c2 ff 
  3e8af7:	62 f1 fd 48 6f 2d ff 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2b8ff]        # 14400 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x4d0>
  3e8afe:	b8 c2 ff 
  3e8b01:	0f 87 26 02 00 00    	ja     3e8d2d <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x48d>
  3e8b07:	62 b1 fe 48 6f 04 2a 	vmovdqu64 zmm0,ZMMWORD PTR [rdx+r13*1]
  3e8b0e:	62 b1 fe 48 6f 8c 2a 	vmovdqu64 zmm1,ZMMWORD PTR [rdx+r13*1+0x1]
  3e8b15:	01 00 00 00 
  3e8b19:	62 b1 fe 48 6f 94 2a 	vmovdqu64 zmm2,ZMMWORD PTR [rdx+r13*1+0x2]
  3e8b20:	02 00 00 00 
  3e8b24:	62 b1 fe 48 6f 9c 2a 	vmovdqu64 zmm3,ZMMWORD PTR [rdx+r13*1+0x3]
  3e8b2b:	03 00 00 00 
  3e8b2f:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8b35:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e8b3b:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8b41:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8b47:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e8b4d:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8b53:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8b59:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e8b5f:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8b65:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e8b6b:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8b71:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e8b77:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e8b7d:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8b83:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e8b89:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e8b8f:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e8b95:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8b9b:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e8ba1:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e8ba7:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e8bad:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e8bb3:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8bb9:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e8bbf:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e8bc6:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e8bcc:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e8bd2:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e8bd8:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e8bdd:	0f 84 dd fe ff ff    	je     3e8ac0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x220>
  3e8be3:	c4 e1 fb 93 e8       	kmovq  rbp,k0
  3e8be8:	0f 1f 84 00 00 00 00 	nop    DWORD PTR [rax+rax*1+0x0]
  3e8bef:	00 
  3e8bf0:	f3 4c 0f bc fd       	tzcnt  r15,rbp
  3e8bf5:	4d 09 ef             	or     r15,r13
  3e8bf8:	49 8b 06             	mov    rax,QWORD PTR [r14]
  3e8bfb:	4c 39 f8             	cmp    rax,r15
  3e8bfe:	49 0f 46 c7          	cmovbe rax,r15
  3e8c02:	48 83 c0 0c          	add    rax,0xc
  3e8c06:	49 89 06             	mov    QWORD PTR [r14],rax
  3e8c09:	49 8b 0c 24          	mov    rcx,QWORD PTR [r12]
  3e8c0d:	4c 01 f9             	add    rcx,r15
  3e8c10:	48 39 c8             	cmp    rax,rcx
  3e8c13:	0f 87 90 00 00 00    	ja     3e8ca9 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x409>
  3e8c19:	48 8b 54 24 10       	mov    rdx,QWORD PTR [rsp+0x10]
  3e8c1e:	4c 29 fa             	sub    rdx,r15
  3e8c21:	0f 82 5a 02 00 00    	jb     3e8e81 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5e1>
  3e8c27:	48 83 fa 03          	cmp    rdx,0x3
  3e8c2b:	0f 86 6b 02 00 00    	jbe    3e8e9c <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5fc>
  3e8c31:	48 8b 44 24 38       	mov    rax,QWORD PTR [rsp+0x38]
  3e8c36:	42 8b 14 38          	mov    edx,DWORD PTR [rax+r15*1]
  3e8c3a:	69 c2 00 b9 79 37    	imul   eax,edx,0x3779b900
  3e8c40:	48 8b 4c 24 18       	mov    rcx,QWORD PTR [rsp+0x18]
  3e8c45:	48 8b 09             	mov    rcx,QWORD PTR [rcx]
  3e8c48:	c1 e8 13             	shr    eax,0x13
  3e8c4b:	8b 04 c1             	mov    eax,DWORD PTR [rcx+rax*8]
  3e8c4e:	89 d1                	mov    ecx,edx
  3e8c50:	c1 e9 18             	shr    ecx,0x18
  3e8c53:	0f a3 c8             	bt     eax,ecx
  3e8c56:	73 39                	jae    3e8c91 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x3f1>
  3e8c58:	48 8b 7c 24 30       	mov    rdi,QWORD PTR [rsp+0x30]
  3e8c5d:	4c 89 fe             	mov    rsi,r15
  3e8c60:	48 89 d9             	mov    rcx,rbx
  3e8c63:	c5 f8 77             	vzeroupper
  3e8c66:	e8 b5 84 01 00       	call   401120 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#0}>
  3e8c6b:	62 71 fe 48 6f 5c 24 	vmovdqu64 zmm11,ZMMWORD PTR [rsp+0x80]
  3e8c72:	02 
  3e8c73:	62 71 fe 48 6f 54 24 	vmovdqu64 zmm10,ZMMWORD PTR [rsp+0xc0]
  3e8c7a:	03 
  3e8c7b:	62 71 fe 48 6f 4c 24 	vmovdqu64 zmm9,ZMMWORD PTR [rsp+0x100]
  3e8c82:	04 
  3e8c83:	62 71 fe 48 6f 44 24 	vmovdqu64 zmm8,ZMMWORD PTR [rsp+0x140]
  3e8c8a:	05 
  3e8c8b:	48 83 f8 01          	cmp    rax,0x1
  3e8c8f:	74 72                	je     3e8d03 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x463>
  3e8c91:	48 83 3b ff          	cmp    QWORD PTR [rbx],0xffffffffffffffff
  3e8c95:	75 59                	jne    3e8cf0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x450>
  3e8c97:	48 8d 45 ff          	lea    rax,[rbp-0x1]
  3e8c9b:	48 21 c5             	and    rbp,rax
  3e8c9e:	0f 85 4c ff ff ff    	jne    3e8bf0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x350>
  3e8ca4:	e9 17 fe ff ff       	jmp    3e8ac0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x220>
  3e8ca9:	48 8b 74 24 08       	mov    rsi,QWORD PTR [rsp+0x8]
  3e8cae:	48 8b 56 18          	mov    rdx,QWORD PTR [rsi+0x18]
  3e8cb2:	31 c9                	xor    ecx,ecx
  3e8cb4:	48 8b 44 24 18       	mov    rax,QWORD PTR [rsp+0x18]
  3e8cb9:	4c 2b 78 20          	sub    r15,QWORD PTR [rax+0x20]
  3e8cbd:	49 0f 43 cf          	cmovae rcx,r15
  3e8cc1:	b8 01 00 00 00       	mov    eax,0x1
  3e8cc6:	48 39 d1             	cmp    rcx,rdx
  3e8cc9:	73 3d                	jae    3e8d08 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x468>
  3e8ccb:	48 8b 76 10          	mov    rsi,QWORD PTR [rsi+0x10]
  3e8ccf:	48 8b 3c 24          	mov    rdi,QWORD PTR [rsp]
  3e8cd3:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  3e8cda:	84 00 00 00 00 00 
  3e8ce0:	80 3c 0e bf          	cmp    BYTE PTR [rsi+rcx*1],0xbf
  3e8ce4:	7f 42                	jg     3e8d28 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x488>
  3e8ce6:	48 ff c1             	inc    rcx
  3e8ce9:	48 39 d1             	cmp    rcx,rdx
  3e8cec:	72 f2                	jb     3e8ce0 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x440>
  3e8cee:	eb 1c                	jmp    3e8d0c <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x46c>
  3e8cf0:	49 ff c7             	inc    r15
  3e8cf3:	31 c0                	xor    eax,eax
  3e8cf5:	4c 89 fa             	mov    rdx,r15
  3e8cf8:	eb 0e                	jmp    3e8d08 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x468>
  3e8cfa:	49 89 06             	mov    QWORD PTR [r14],rax
  3e8cfd:	49 89 56 08          	mov    QWORD PTR [r14+0x8],rdx
  3e8d01:	eb 10                	jmp    3e8d13 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x473>
  3e8d03:	b8 01 00 00 00       	mov    eax,0x1
  3e8d08:	48 8b 3c 24          	mov    rdi,QWORD PTR [rsp]
  3e8d0c:	48 89 07             	mov    QWORD PTR [rdi],rax
  3e8d0f:	48 89 57 08          	mov    QWORD PTR [rdi+0x8],rdx
  3e8d13:	48 81 c4 88 01 00 00 	add    rsp,0x188
  3e8d1a:	5b                   	pop    rbx
  3e8d1b:	41 5c                	pop    r12
  3e8d1d:	41 5d                	pop    r13
  3e8d1f:	41 5e                	pop    r14
  3e8d21:	41 5f                	pop    r15
  3e8d23:	5d                   	pop    rbp
  3e8d24:	c5 f8 77             	vzeroupper
  3e8d27:	c3                   	ret
  3e8d28:	48 89 ca             	mov    rdx,rcx
  3e8d2b:	eb df                	jmp    3e8d0c <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x46c>
  3e8d2d:	49 8d 47 03          	lea    rax,[r15+0x3]
  3e8d31:	48 39 c8             	cmp    rax,rcx
  3e8d34:	0f 83 28 01 00 00    	jae    3e8e62 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5c2>
  3e8d3a:	62 f1 fe 48 6f 84 0a 	vmovdqu64 zmm0,ZMMWORD PTR [rdx+rcx*1-0x43]
  3e8d41:	bd ff ff ff 
  3e8d45:	62 f1 fe 48 6f 8c 0a 	vmovdqu64 zmm1,ZMMWORD PTR [rdx+rcx*1-0x42]
  3e8d4c:	be ff ff ff 
  3e8d50:	62 f1 fe 48 6f 94 0a 	vmovdqu64 zmm2,ZMMWORD PTR [rdx+rcx*1-0x41]
  3e8d57:	bf ff ff ff 
  3e8d5b:	62 f1 fe 48 6f 5c 0a 	vmovdqu64 zmm3,ZMMWORD PTR [rdx+rcx*1-0x40]
  3e8d62:	ff 
  3e8d63:	62 71 fd 48 6f ec    	vmovdqa64 zmm13,zmm4
  3e8d69:	62 f2 75 48 04 e4    	vpmaddubsw zmm4,zmm1,zmm4
  3e8d6f:	62 71 fd 48 6f f5    	vmovdqa64 zmm14,zmm5
  3e8d75:	62 f1 75 48 d5 ed    	vpmullw zmm5,zmm1,zmm5
  3e8d7b:	62 f2 4d 48 7d ec    	vpermt2b zmm5,zmm6,zmm4
  3e8d81:	62 f1 55 48 fc e0    	vpaddb zmm4,zmm5,zmm0
  3e8d87:	62 f2 5d 48 8d e7    	vpermb zmm4,zmm4,zmm7
  3e8d8d:	62 71 fd 48 6f e6    	vmovdqa64 zmm12,zmm6
  3e8d93:	62 d2 6d 48 04 f5    	vpmaddubsw zmm6,zmm2,zmm13
  3e8d99:	62 d1 6d 48 d5 fe    	vpmullw zmm7,zmm2,zmm14
  3e8d9f:	62 f2 1d 48 7d fe    	vpermt2b zmm7,zmm12,zmm6
  3e8da5:	62 f1 45 48 fc c9    	vpaddb zmm1,zmm7,zmm1
  3e8dab:	62 d2 75 48 8d cb    	vpermb zmm1,zmm1,zmm11
  3e8db1:	62 f1 f5 48 db cc    	vpandq zmm1,zmm1,zmm4
  3e8db7:	62 d2 7d 48 04 e5    	vpmaddubsw zmm4,zmm0,zmm13
  3e8dbd:	62 d1 7d 48 d5 c6    	vpmullw zmm0,zmm0,zmm14
  3e8dc3:	62 f2 1d 48 7d c4    	vpermt2b zmm0,zmm12,zmm4
  3e8dc9:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e8dcf:	62 d2 7d 48 8d c2    	vpermb zmm0,zmm0,zmm10
  3e8dd5:	62 d2 65 48 04 e5    	vpmaddubsw zmm4,zmm3,zmm13
  3e8ddb:	62 d1 65 48 d5 f6    	vpmullw zmm6,zmm3,zmm14
  3e8de1:	62 f2 1d 48 7d f4    	vpermt2b zmm6,zmm12,zmm4
  3e8de7:	62 f1 4d 48 fc d2    	vpaddb zmm2,zmm6,zmm2
  3e8ded:	62 d2 6d 48 8d d1    	vpermb zmm2,zmm2,zmm9
  3e8df3:	62 f3 f5 48 25 d0 80 	vpternlogq zmm2,zmm1,zmm0,0x80
  3e8dfa:	62 f1 65 48 fc c5    	vpaddb zmm0,zmm3,zmm5
  3e8e00:	62 d2 7d 48 8d c0    	vpermb zmm0,zmm0,zmm8
  3e8e06:	62 f2 6d 48 26 c0    	vptestmb k0,zmm2,zmm0
  3e8e0c:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e8e11:	4c 8b 24 24          	mov    r12,QWORD PTR [rsp]
  3e8e15:	4c 8b 6c 24 08       	mov    r13,QWORD PTR [rsp+0x8]
  3e8e1a:	74 4c                	je     3e8e68 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5c8>
  3e8e1c:	48 8d 59 bd          	lea    rbx,[rcx-0x43]
  3e8e20:	c4 61 fb 93 f0       	kmovq  r14,k0
  3e8e25:	eb 09                	jmp    3e8e30 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x590>
  3e8e27:	49 8d 46 ff          	lea    rax,[r14-0x1]
  3e8e2b:	49 21 c6             	and    r14,rax
  3e8e2e:	74 38                	je     3e8e68 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5c8>
  3e8e30:	f3 49 0f bc f6       	tzcnt  rsi,r14
  3e8e35:	48 01 de             	add    rsi,rbx
  3e8e38:	4c 39 fe             	cmp    rsi,r15
  3e8e3b:	72 ea                	jb     3e8e27 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x587>
  3e8e3d:	4c 89 ef             	mov    rdi,r13
  3e8e40:	48 89 cd             	mov    rbp,rcx
  3e8e43:	c5 f8 77             	vzeroupper
  3e8e46:	e8 a5 85 01 00       	call   4013f0 <<matcher_rs::search::window::Windows>::bounded::<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>
  3e8e4b:	48 89 e9             	mov    rcx,rbp
  3e8e4e:	48 83 f8 02          	cmp    rax,0x2
  3e8e52:	74 d3                	je     3e8e27 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x587>
  3e8e54:	49 89 04 24          	mov    QWORD PTR [r12],rax
  3e8e58:	49 89 54 24 08       	mov    QWORD PTR [r12+0x8],rdx
  3e8e5d:	e9 b1 fe ff ff       	jmp    3e8d13 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x473>
  3e8e62:	4c 8b 24 24          	mov    r12,QWORD PTR [rsp]
  3e8e66:	eb 07                	jmp    3e8e6f <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x5cf>
  3e8e68:	48 83 c1 fd          	add    rcx,0xfffffffffffffffd
  3e8e6c:	49 89 cf             	mov    r15,rcx
  3e8e6f:	4d 89 7c 24 08       	mov    QWORD PTR [r12+0x8],r15
  3e8e74:	49 c7 04 24 02 00 00 	mov    QWORD PTR [r12],0x2
  3e8e7b:	00 
  3e8e7c:	e9 92 fe ff ff       	jmp    3e8d13 <matcher_rs::search::simd::x86::vbmi::<false, core::result::Result<usize, usize>, [[u8; 64]; 5], <matcher_rs::search::window::Windows>::bounded<matcher_rs::query::literals::plain::scan_windows::{closure#0}>::{closure#1}>+0x473>
  3e8e81:	48 8d 0d 80 75 10 00 	lea    rcx,[rip+0x107580]        # 4f0408 <anon.23c302dfe3f2aa2b96211d16099ddb38.66.llvm.7859893798099400592+0x1ba8>
  3e8e88:	4c 89 ff             	mov    rdi,r15
  3e8e8b:	48 8b 54 24 10       	mov    rdx,QWORD PTR [rsp+0x10]
  3e8e90:	48 89 d6             	mov    rsi,rdx
  3e8e93:	c5 f8 77             	vzeroupper
  3e8e96:	ff 15 74 dd 10 00    	call   QWORD PTR [rip+0x10dd74]        # 4f6c10 <_DYNAMIC+0x280>
  3e8e9c:	48 8d 0d cd a0 10 00 	lea    rcx,[rip+0x10a0cd]        # 4f2f70 <matcher_rs::views::mapping::NORMALIZE+0x220>
  3e8ea3:	be 04 00 00 00       	mov    esi,0x4
  3e8ea8:	31 ff                	xor    edi,edi
  3e8eaa:	c5 f8 77             	vzeroupper
  3e8ead:	ff 15 5d dd 10 00    	call   QWORD PTR [rip+0x10dd5d]        # 4f6c10 <_DYNAMIC+0x280>
  3e8eb3:	cc                   	int3
  3e8eb4:	cc                   	int3
  3e8eb5:	cc                   	int3
  3e8eb6:	cc                   	int3
  3e8eb7:	cc                   	int3
  3e8eb8:	cc                   	int3
  3e8eb9:	cc                   	int3
  3e8eba:	cc                   	int3
  3e8ebb:	cc                   	int3
  3e8ebc:	cc                   	int3
  3e8ebd:	cc                   	int3
  3e8ebe:	cc                   	int3
  3e8ebf:	cc                   	int3

00000000003e9a50 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>>:
  3e9a50:	48 83 fa 43          	cmp    rdx,0x43
  3e9a54:	0f 83 14 01 00 00    	jae    3e9b6e <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x11e>
  3e9a5a:	48 83 fa 03          	cmp    rdx,0x3
  3e9a5e:	0f 82 3c 03 00 00    	jb     3e9da0 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x350>
  3e9a64:	48 83 c2 fd          	add    rdx,0xfffffffffffffffd
  3e9a68:	0f 84 32 03 00 00    	je     3e9da0 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x350>
  3e9a6e:	48 c7 c0 ff ff ff ff 	mov    rax,0xffffffffffffffff
  3e9a75:	89 d1                	mov    ecx,edx
  3e9a77:	48 d3 e0             	shl    rax,cl
  3e9a7a:	48 f7 d0             	not    rax
  3e9a7d:	c4 e1 fb 92 c8       	kmovq  k1,rax
  3e9a82:	62 f1 7f c9 6f 06    	vmovdqu8 zmm0{k1}{z},ZMMWORD PTR [rsi]
  3e9a88:	62 f1 7f c9 6f 8e 01 	vmovdqu8 zmm1{k1}{z},ZMMWORD PTR [rsi+0x1]
  3e9a8f:	00 00 00 
  3e9a92:	62 f1 7f c9 6f 96 02 	vmovdqu8 zmm2{k1}{z},ZMMWORD PTR [rsi+0x2]
  3e9a99:	00 00 00 
  3e9a9c:	62 f2 7d 48 79 1d 1a 	vpbroadcastw zmm3,WORD PTR [rip+0xffffffffffc2ab1a]        # 145c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x690>
  3e9aa3:	ab c2 ff 
  3e9aa6:	62 f2 75 48 04 e3    	vpmaddubsw zmm4,zmm1,zmm3
  3e9aac:	62 f1 fd 48 6f 2d 4a 	vmovdqa64 zmm5,ZMMWORD PTR [rip+0xffffffffffc2ab4a]        # 14600 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6d0>
  3e9ab3:	ab c2 ff 
  3e9ab6:	62 f1 75 48 d5 f5    	vpmullw zmm6,zmm1,zmm5
  3e9abc:	62 f1 fd 48 6f 3d 7a 	vmovdqa64 zmm7,ZMMWORD PTR [rip+0xffffffffffc2ab7a]        # 14640 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x710>
  3e9ac3:	ab c2 ff 
  3e9ac6:	62 f2 45 48 7d f4    	vpermt2b zmm6,zmm7,zmm4
  3e9acc:	62 f1 4d 48 fc e0    	vpaddb zmm4,zmm6,zmm0
  3e9ad2:	62 f2 5d 48 8d 27    	vpermb zmm4,zmm4,ZMMWORD PTR [rdi]
  3e9ad8:	62 72 6d 48 04 c3    	vpmaddubsw zmm8,zmm2,zmm3
  3e9ade:	62 71 6d 48 d5 cd    	vpmullw zmm9,zmm2,zmm5
  3e9ae4:	62 52 45 48 7d c8    	vpermt2b zmm9,zmm7,zmm8
  3e9aea:	62 f1 35 48 fc c9    	vpaddb zmm1,zmm9,zmm1
  3e9af0:	62 f2 75 48 8d 4f 01 	vpermb zmm1,zmm1,ZMMWORD PTR [rdi+0x40]
  3e9af7:	62 72 7d 48 04 c3    	vpmaddubsw zmm8,zmm0,zmm3
  3e9afd:	62 f1 7d 48 d5 c5    	vpmullw zmm0,zmm0,zmm5
  3e9b03:	62 d2 45 48 7d c0    	vpermt2b zmm0,zmm7,zmm8
  3e9b09:	62 f1 6d 48 fc c0    	vpaddb zmm0,zmm2,zmm0
  3e9b0f:	62 f2 7d 48 8d 47 02 	vpermb zmm0,zmm0,ZMMWORD PTR [rdi+0x80]
  3e9b16:	62 71 7f c9 6f 86 03 	vmovdqu8 zmm8{k1}{z},ZMMWORD PTR [rsi+0x3]
  3e9b1d:	00 00 00 
  3e9b20:	62 f3 f5 48 25 c4 80 	vpternlogq zmm0,zmm1,zmm4,0x80
  3e9b27:	62 f2 3d 48 04 cb    	vpmaddubsw zmm1,zmm8,zmm3
  3e9b2d:	62 f1 3d 48 d5 dd    	vpmullw zmm3,zmm8,zmm5
  3e9b33:	62 f2 45 48 7d d9    	vpermt2b zmm3,zmm7,zmm1
  3e9b39:	62 f1 65 48 fc ca    	vpaddb zmm1,zmm3,zmm2
  3e9b3f:	62 f2 75 48 8d 4f 03 	vpermb zmm1,zmm1,ZMMWORD PTR [rdi+0xc0]
  3e9b46:	62 f1 3d 48 fc d6    	vpaddb zmm2,zmm8,zmm6
  3e9b4c:	62 f2 6d 48 8d 57 04 	vpermb zmm2,zmm2,ZMMWORD PTR [rdi+0x100]
  3e9b53:	62 f3 fd 48 25 d1 80 	vpternlogq zmm2,zmm0,zmm1,0x80
  3e9b5a:	62 f2 6d 48 26 c2    	vptestmb k0,zmm2,zmm2
  3e9b60:	31 c0                	xor    eax,eax
  3e9b62:	c4 e1 f8 99 c8       	ktestq k1,k0
  3e9b67:	0f 95 c0             	setne  al
  3e9b6a:	c5 f8 77             	vzeroupper
  3e9b6d:	c3                   	ret
  3e9b6e:	62 f1 fe 48 6f 3f    	vmovdqu64 zmm7,ZMMWORD PTR [rdi]
  3e9b74:	62 f1 fe 48 6f 5f 01 	vmovdqu64 zmm3,ZMMWORD PTR [rdi+0x40]
  3e9b7b:	62 f1 fe 48 6f 57 02 	vmovdqu64 zmm2,ZMMWORD PTR [rdi+0x80]
  3e9b82:	62 f1 fe 48 6f 4f 03 	vmovdqu64 zmm1,ZMMWORD PTR [rdi+0xc0]
  3e9b89:	62 f1 fe 48 6f 47 04 	vmovdqu64 zmm0,ZMMWORD PTR [rdi+0x100]
  3e9b90:	48 8d 7a bd          	lea    rdi,[rdx-0x43]
  3e9b94:	48 89 f9             	mov    rcx,rdi
  3e9b97:	48 83 e1 c0          	and    rcx,0xffffffffffffffc0
  3e9b9b:	48 83 c1 40          	add    rcx,0x40
  3e9b9f:	41 b8 43 00 00 00    	mov    r8d,0x43
  3e9ba5:	62 f2 7d 48 79 2d 11 	vpbroadcastw zmm5,WORD PTR [rip+0xffffffffffc2aa11]        # 145c0 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x690>
  3e9bac:	aa c2 ff 
  3e9baf:	62 f1 fd 48 6f 35 47 	vmovdqa64 zmm6,ZMMWORD PTR [rip+0xffffffffffc2aa47]        # 14600 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x6d0>
  3e9bb6:	aa c2 ff 
  3e9bb9:	62 f1 fd 48 6f 25 7d 	vmovdqa64 zmm4,ZMMWORD PTR [rip+0xffffffffffc2aa7d]        # 14640 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.0.llvm.17119286491494515003+0x710>
  3e9bc0:	aa c2 ff 
  3e9bc3:	b8 01 00 00 00       	mov    eax,0x1
  3e9bc8:	0f 1f 84 00 00 00 00 	nop    DWORD PTR [rax+rax*1+0x0]
  3e9bcf:	00 
  3e9bd0:	62 31 fe 48 6f 84 06 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+r8*1-0x43]
  3e9bd7:	bd ff ff ff 
  3e9bdb:	62 31 fe 48 6f 8c 06 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+r8*1-0x42]
  3e9be2:	be ff ff ff 
  3e9be6:	62 31 fe 48 6f 94 06 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+r8*1-0x41]
  3e9bed:	bf ff ff ff 
  3e9bf1:	62 31 fe 48 6f 5c 06 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+r8*1-0x40]
  3e9bf8:	ff 
  3e9bf9:	62 72 35 48 04 e5    	vpmaddubsw zmm12,zmm9,zmm5
  3e9bff:	62 71 35 48 d5 ee    	vpmullw zmm13,zmm9,zmm6
  3e9c05:	62 52 5d 48 7d ec    	vpermt2b zmm13,zmm4,zmm12
  3e9c0b:	62 51 15 48 fc e0    	vpaddb zmm12,zmm13,zmm8
  3e9c11:	62 72 1d 48 8d e7    	vpermb zmm12,zmm12,zmm7
  3e9c17:	62 72 2d 48 04 f5    	vpmaddubsw zmm14,zmm10,zmm5
  3e9c1d:	62 71 2d 48 d5 fe    	vpmullw zmm15,zmm10,zmm6
  3e9c23:	62 52 5d 48 7d fe    	vpermt2b zmm15,zmm4,zmm14
  3e9c29:	62 51 05 48 fc c9    	vpaddb zmm9,zmm15,zmm9
  3e9c2f:	62 72 35 48 8d cb    	vpermb zmm9,zmm9,zmm3
  3e9c35:	62 51 b5 48 db cc    	vpandq zmm9,zmm9,zmm12
  3e9c3b:	62 72 3d 48 04 e5    	vpmaddubsw zmm12,zmm8,zmm5
  3e9c41:	62 71 3d 48 d5 c6    	vpmullw zmm8,zmm8,zmm6
  3e9c47:	62 52 5d 48 7d c4    	vpermt2b zmm8,zmm4,zmm12
  3e9c4d:	62 51 2d 48 fc c0    	vpaddb zmm8,zmm10,zmm8
  3e9c53:	62 72 3d 48 8d c2    	vpermb zmm8,zmm8,zmm2
  3e9c59:	62 72 25 48 04 e5    	vpmaddubsw zmm12,zmm11,zmm5
  3e9c5f:	62 71 25 48 d5 f6    	vpmullw zmm14,zmm11,zmm6
  3e9c65:	62 52 5d 48 7d f4    	vpermt2b zmm14,zmm4,zmm12
  3e9c6b:	62 51 0d 48 fc d2    	vpaddb zmm10,zmm14,zmm10
  3e9c71:	62 72 2d 48 8d d1    	vpermb zmm10,zmm10,zmm1
  3e9c77:	62 53 b5 48 25 d0 80 	vpternlogq zmm10,zmm9,zmm8,0x80
  3e9c7e:	62 51 25 48 fc c5    	vpaddb zmm8,zmm11,zmm13
  3e9c84:	62 72 3d 48 8d c0    	vpermb zmm8,zmm8,zmm0
  3e9c8a:	62 d2 2d 48 27 c0    	vptestmd k0,zmm10,zmm8
  3e9c90:	c5 f8 98 c0          	kortestw k0,k0
  3e9c94:	0f 85 0b 01 00 00    	jne    3e9da5 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x355>
  3e9c9a:	49 83 c0 40          	add    r8,0x40
  3e9c9e:	49 39 d0             	cmp    r8,rdx
  3e9ca1:	0f 86 29 ff ff ff    	jbe    3e9bd0 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x180>
  3e9ca7:	4c 8d 41 03          	lea    r8,[rcx+0x3]
  3e9cab:	49 39 d0             	cmp    r8,rdx
  3e9cae:	0f 83 f5 00 00 00    	jae    3e9da9 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x359>
  3e9cb4:	62 71 fe 48 6f 84 16 	vmovdqu64 zmm8,ZMMWORD PTR [rsi+rdx*1-0x43]
  3e9cbb:	bd ff ff ff 
  3e9cbf:	62 71 fe 48 6f 8c 16 	vmovdqu64 zmm9,ZMMWORD PTR [rsi+rdx*1-0x42]
  3e9cc6:	be ff ff ff 
  3e9cca:	62 71 fe 48 6f 94 16 	vmovdqu64 zmm10,ZMMWORD PTR [rsi+rdx*1-0x41]
  3e9cd1:	bf ff ff ff 
  3e9cd5:	62 71 fe 48 6f 5c 16 	vmovdqu64 zmm11,ZMMWORD PTR [rsi+rdx*1-0x40]
  3e9cdc:	ff 
  3e9cdd:	62 72 35 48 04 e5    	vpmaddubsw zmm12,zmm9,zmm5
  3e9ce3:	62 71 35 48 d5 ee    	vpmullw zmm13,zmm9,zmm6
  3e9ce9:	62 52 5d 48 7d ec    	vpermt2b zmm13,zmm4,zmm12
  3e9cef:	62 51 15 48 fc e0    	vpaddb zmm12,zmm13,zmm8
  3e9cf5:	62 f2 1d 48 8d ff    	vpermb zmm7,zmm12,zmm7
  3e9cfb:	62 72 2d 48 04 e5    	vpmaddubsw zmm12,zmm10,zmm5
  3e9d01:	62 71 2d 48 d5 f6    	vpmullw zmm14,zmm10,zmm6
  3e9d07:	62 52 5d 48 7d f4    	vpermt2b zmm14,zmm4,zmm12
  3e9d0d:	62 51 0d 48 fc c9    	vpaddb zmm9,zmm14,zmm9
  3e9d13:	62 f2 35 48 8d db    	vpermb zmm3,zmm9,zmm3
  3e9d19:	62 f1 e5 48 db df    	vpandq zmm3,zmm3,zmm7
  3e9d1f:	62 f2 3d 48 04 fd    	vpmaddubsw zmm7,zmm8,zmm5
  3e9d25:	62 71 3d 48 d5 c6    	vpmullw zmm8,zmm8,zmm6
  3e9d2b:	62 72 5d 48 7d c7    	vpermt2b zmm8,zmm4,zmm7
  3e9d31:	62 d1 2d 48 fc f8    	vpaddb zmm7,zmm10,zmm8
  3e9d37:	62 f2 45 48 8d d2    	vpermb zmm2,zmm7,zmm2
  3e9d3d:	62 f2 25 48 04 ed    	vpmaddubsw zmm5,zmm11,zmm5
  3e9d43:	62 f1 25 48 d5 f6    	vpmullw zmm6,zmm11,zmm6
  3e9d49:	62 f2 5d 48 7d f5    	vpermt2b zmm6,zmm4,zmm5
  3e9d4f:	62 d1 4d 48 fc e2    	vpaddb zmm4,zmm6,zmm10
  3e9d55:	62 f2 5d 48 8d c9    	vpermb zmm1,zmm4,zmm1
  3e9d5b:	62 f3 e5 48 25 ca 80 	vpternlogq zmm1,zmm3,zmm2,0x80
  3e9d62:	62 d1 25 48 fc d5    	vpaddb zmm2,zmm11,zmm13
  3e9d68:	62 f2 6d 48 8d c0    	vpermb zmm0,zmm2,zmm0
  3e9d6e:	62 f2 75 48 26 c0    	vptestmb k0,zmm1,zmm0
  3e9d74:	c4 e1 f8 98 c0       	kortestq k0,k0
  3e9d79:	74 1b                	je     3e9d96 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x346>
  3e9d7b:	c4 e1 fb 93 f0       	kmovq  rsi,k0
  3e9d80:	f3 4c 0f bc c6       	tzcnt  r8,rsi
  3e9d85:	49 01 f8             	add    r8,rdi
  3e9d88:	49 39 c8             	cmp    r8,rcx
  3e9d8b:	73 18                	jae    3e9da5 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x355>
  3e9d8d:	4c 8d 46 ff          	lea    r8,[rsi-0x1]
  3e9d91:	4c 21 c6             	and    rsi,r8
  3e9d94:	75 ea                	jne    3e9d80 <matcher_rs::search::simd::x86::vbmi::<false, (), [[u8; 64]; 5], <matcher_rs::search::window::Windows>::clear_vector_blocks::{closure#0}::{closure#0}>+0x330>
  3e9d96:	48 83 c2 fd          	add    rdx,0xfffffffffffffffd
  3e9d9a:	31 c0                	xor    eax,eax
  3e9d9c:	c5 f8 77             	vzeroupper
  3e9d9f:	c3                   	ret
  3e9da0:	31 d2                	xor    edx,edx
  3e9da2:	31 c0                	xor    eax,eax
  3e9da4:	c3                   	ret
  3e9da5:	c5 f8 77             	vzeroupper
  3e9da8:	c3                   	ret
  3e9da9:	31 c0                	xor    eax,eax
  3e9dab:	48 89 ca             	mov    rdx,rcx
  3e9dae:	c5 f8 77             	vzeroupper
  3e9db1:	c3                   	ret
  3e9db2:	cc                   	int3
  3e9db3:	cc                   	int3
  3e9db4:	cc                   	int3
  3e9db5:	cc                   	int3
  3e9db6:	cc                   	int3
  3e9db7:	cc                   	int3
  3e9db8:	cc                   	int3
  3e9db9:	cc                   	int3
  3e9dba:	cc                   	int3
  3e9dbb:	cc                   	int3
  3e9dbc:	cc                   	int3
  3e9dbd:	cc                   	int3
  3e9dbe:	cc                   	int3
  3e9dbf:	cc                   	int3

