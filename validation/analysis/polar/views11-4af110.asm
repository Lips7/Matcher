
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

00000000004af110 :
  4af110:	push   rbp
  4af111:	push   r15
  4af113:	push   r14
  4af115:	push   r13
  4af117:	push   r12
  4af119:	push   rbx
  4af11a:	sub    rsp,0x248
  4af121:	mov    rbx,rcx
  4af124:	mov    rbp,rdx
  4af127:	mov    r15,rdi
  4af12a:	mov    QWORD PTR [rsp+0xa8],r8
  4af132:	mov    QWORD PTR [rsp+0x120],r8
  4af13a:	mov    QWORD PTR [rsp+0x138],r9
  4af142:	mov    QWORD PTR [rsp+0x128],r9
  4af14a:	mov    QWORD PTR [rsp+0xc0],rdi
  4af152:	mov    DWORD PTR [rsp+0xc8],0x0
  4af15d:	mov    QWORD PTR [rsp+0xd0],rdi
  4af165:	mov    DWORD PTR [rsp+0xd8],0x0
  4af170:	mov    QWORD PTR [rsp+0xe0],rdi
  4af178:	mov    DWORD PTR [rsp+0xe8],0x0
  4af183:	mov    QWORD PTR [rsp+0xf0],rdi
  4af18b:	mov    DWORD PTR [rsp+0xf8],0x0
  4af196:	pxor   xmm0,xmm0
  4af19a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4af1a3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4af1ac:	mov    QWORD PTR [rsp+0x18],0x1
  4af1b5:	mov    QWORD PTR [rsp+0x20],0x0
  4af1be:	mov    QWORD PTR [rsp+0x28],0x1
  4af1c7:	mov    QWORD PTR [rsp+0x30],0x0
  4af1d0:	mov    QWORD PTR [rsp+0x38],0x1
  4af1d9:	mov    QWORD PTR [rsp+0x40],0x0
  4af1e2:	mov    QWORD PTR [rsp+0x48],0x1
  4af1eb:	mov    QWORD PTR [rsp+0x50],0x0
  4af1f4:	mov    r13,rcx
  4af1f7:	shl    r13,0x4
  4af1fb:	add    r13,rdx
  4af1fe:	xor    r11d,r11d
  4af201:	mov    QWORD PTR [rsp+0xa0],rdx
  4af209:	mov    DWORD PTR [rsp+0x74],esi
  4af20d:	mov    QWORD PTR [rsp+0x130],r13
  4af215:	test   sil,0x1
  4af219:	je     4af450 
  4af21f:	mov    eax,0x4
  4af224:	xor    r12d,r12d
  4af227:	movabs rsi,0x8080808080808080
  4af231:	lea    r8,[r12*8+0x4]
  4af239:	inc    r12
  4af23c:	neg    rax
  4af23f:	nop
  4af240:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4af246:	je     4af273 
  4af248:	add    r8,0x8
  4af24c:	lea    rcx,[rax+r12*1]
  4af250:	inc    rcx
  4af253:	inc    r12
  4af256:	cmp    rcx,0x1
  4af25a:	jne    4af240 
  4af25c:	jmp    4af530 
  4af261:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af270:	inc    r11
  4af273:	cmp    rbp,r13
  4af276:	je     4afc2e 
  4af27c:	mov    rax,rbp
  4af27f:	add    rbp,0x10
  4af283:	mov    rcx,QWORD PTR [rax+0x8]
  4af287:	lea    rdx,[rcx-0x1]
  4af28b:	cmp    rdx,0xffe
  4af292:	ja     4af270 
  4af294:	mov    rdi,QWORD PTR [rax]
  4af297:	cmp    BYTE PTR [rdi],0x0
  4af29a:	js     4af43e 
  4af2a0:	mov    r14,r11
  4af2a3:	mov    edx,ecx
  4af2a5:	and    edx,0xfc0
  4af2ab:	lea    r9,[rdi+rdx*1]
  4af2af:	test   rdx,rdx
  4af2b2:	je     4af302 
  4af2b4:	xor    eax,eax
  4af2b6:	cs nop WORD PTR [rax+rax*1+0x0]
  4af2c0:	lea    r10,[rdi+rax*1]
  4af2c4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4af2c9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4af2cf:	por    xmm1,xmm0
  4af2d3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4af2d9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4af2df:	por    xmm2,xmm0
  4af2e3:	por    xmm2,xmm1
  4af2e7:	pmovmskb r11d,xmm2
  4af2ec:	test   r11d,r11d
  4af2ef:	jne    4af3e0 
  4af2f5:	add    rax,0x40
  4af2f9:	add    r10,0x40
  4af2fd:	cmp    r10,r9
  4af300:	jne    4af2c0 
  4af302:	mov    rax,rcx
  4af305:	and    rax,0x38
  4af309:	mov    r11,r14
  4af30c:	je     4af333 
  4af30e:	xor    r10d,r10d
  4af311:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af320:	test   QWORD PTR [r9+r10*1],rsi
  4af324:	jne    4af3b7 
  4af32a:	add    r10,0x8
  4af32e:	cmp    rax,r10
  4af331:	jne    4af320 
  4af333:	mov    r10d,ecx
  4af336:	and    r10d,0x7
  4af33a:	je     4af270 
  4af340:	cmp    BYTE PTR [r9+rax*1],0x0
  4af345:	js     4af3b7 
  4af347:	cmp    r10d,0x1
  4af34b:	je     4af270 
  4af351:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4af357:	js     4af3b7 
  4af359:	cmp    r10d,0x2
  4af35d:	je     4af270 
  4af363:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4af369:	js     4af3b7 
  4af36b:	cmp    r10d,0x3
  4af36f:	je     4af270 
  4af375:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4af37b:	js     4af3b7 
  4af37d:	cmp    r10d,0x4
  4af381:	je     4af270 
  4af387:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4af38d:	js     4af3b7 
  4af38f:	cmp    r10d,0x5
  4af393:	je     4af270 
  4af399:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4af39f:	js     4af3b7 
  4af3a1:	cmp    r10d,0x6
  4af3a5:	je     4af270 
  4af3ab:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4af3b1:	jns    4af270 
  4af3b7:	test   rdx,rdx
  4af3ba:	je     4af3cb 
  4af3bc:	cmp    rdx,rcx
  4af3bf:	je     4af3cb 
  4af3c1:	cmp    BYTE PTR [r9],0xc0
  4af3c5:	jl     4afed6 
  4af3cb:	and    ecx,0x3f
  4af3ce:	mov    r10,r9
  4af3d1:	jmp    4af401 
  4af3d3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af3e0:	test   rax,rax
  4af3e3:	mov    r11,r14
  4af3e6:	je     4af3fe 
  4af3e8:	cmp    rcx,rax
  4af3eb:	jbe    4af3f8 
  4af3ed:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4af3f1:	jge    4af3fe 
  4af3f3:	jmp    4afec3 
  4af3f8:	jne    4afec3 
  4af3fe:	sub    rcx,rax
  4af401:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4af40d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4af415:	inc    r11
  4af418:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4af41d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4af422:	cmp    r12,0x5
  4af426:	mov    eax,0x4
  4af42b:	cmovae rax,r12
  4af42f:	cmp    r12,0x3
  4af433:	jbe    4af231 
  4af439:	jmp    4af530 
  4af43e:	mov    r10,rdi
  4af441:	jmp    4af401 
  4af443:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af450:	mov    edx,0x4
  4af455:	xor    eax,eax
  4af457:	lea    rcx,[rax*8+0x4]
  4af45f:	inc    rax
  4af462:	neg    rdx
  4af465:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af470:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4af476:	je     4af4a0 
  4af478:	add    rcx,0x8
  4af47c:	lea    rdi,[rdx+rax*1]
  4af480:	inc    rdi
  4af483:	inc    rax
  4af486:	cmp    rdi,0x1
  4af48a:	jne    4af470 
  4af48c:	jmp    4af530 
  4af491:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af4a0:	cmp    rbp,r13
  4af4a3:	je     4afc2e 
  4af4a9:	mov    r9,r11
  4af4ac:	mov    rdi,rbp
  4af4af:	nop
  4af4b0:	mov    rdx,QWORD PTR [rdi+0x8]
  4af4b4:	lea    r8,[rdx-0x1]
  4af4b8:	cmp    r8,0xffe
  4af4bf:	jbe    4af4e0 
  4af4c1:	add    rdi,0x10
  4af4c5:	inc    r9
  4af4c8:	cmp    rdi,r13
  4af4cb:	jne    4af4b0 
  4af4cd:	jmp    4afc2e 
  4af4d2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af4e0:	mov    r8,QWORD PTR [rdi]
  4af4e3:	lea    r11,[r9+0x1]
  4af4e7:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4af4f2:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4af4fa:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4af4ff:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4af504:	cmp    rax,0x5
  4af508:	mov    edx,0x4
  4af50d:	cmovae rdx,rax
  4af511:	lea    rbp,[rdi+0x10]
  4af515:	cmp    rax,0x3
  4af519:	jbe    4af457 
  4af51f:	inc    r9
  4af522:	add    rdi,0x10
  4af526:	mov    r11,r9
  4af529:	mov    rbp,rdi
  4af52c:	nop    DWORD PTR [rax+0x0]
  4af530:	mov    r14,QWORD PTR [rsp+0x18]
  4af535:	mov    rdx,QWORD PTR [rsp+0x20]
  4af53a:	mov    r12,QWORD PTR [rsp+0x28]
  4af53f:	mov    r8,QWORD PTR [rsp+0x30]
  4af544:	mov    r9,QWORD PTR [rsp+0x38]
  4af549:	mov    rdi,QWORD PTR [rsp+0x40]
  4af54e:	mov    rax,QWORD PTR [rsp+0x48]
  4af553:	mov    QWORD PTR [rsp+0x98],rax
  4af55b:	cmp    rdx,r8
  4af55e:	mov    rsi,r8
  4af561:	cmovb  rsi,rdx
  4af565:	mov    rcx,QWORD PTR [rsp+0x50]
  4af56a:	cmp    rsi,rdi
  4af56d:	mov    QWORD PTR [rsp+0x10],rdi
  4af572:	cmovae rsi,rdi
  4af576:	cmp    rsi,rcx
  4af579:	cmovae rsi,rcx
  4af57d:	test   rsi,rsi
  4af580:	mov    QWORD PTR [rsp+0x60],r9
  4af585:	je     4afa60 
  4af58b:	mov    QWORD PTR [rsp+0x8],r8
  4af590:	mov    QWORD PTR [rsp+0x148],rbp
  4af598:	mov    QWORD PTR [rsp+0x150],r11
  4af5a0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4af5a8:	mov    rdi,QWORD PTR [rsp+0x100]
  4af5b0:	mov    r8,QWORD PTR [rsp+0x108]
  4af5b8:	mov    r11,rdi
  4af5bb:	shl    r11,0x4
  4af5bf:	mov    rax,QWORD PTR [rsp+0xa0]
  4af5c7:	add    r11,rax
  4af5ca:	mov    QWORD PTR [rsp+0x1a8],r11
  4af5d2:	mov    r11,r8
  4af5d5:	shl    r11,0x4
  4af5d9:	add    r11,rax
  4af5dc:	mov    QWORD PTR [rsp+0x1a0],r11
  4af5e4:	mov    r11,QWORD PTR [rsp+0x110]
  4af5ec:	mov    r13,r11
  4af5ef:	shl    r13,0x4
  4af5f3:	add    r13,rax
  4af5f6:	mov    QWORD PTR [rsp+0x188],r13
  4af5fe:	mov    r13,QWORD PTR [rsp+0x118]
  4af606:	mov    rbp,r13
  4af609:	shl    rbp,0x4
  4af60d:	add    rbp,rax
  4af610:	mov    QWORD PTR [rsp+0x170],rbp
  4af618:	mov    QWORD PTR [rsp+0x58],rdi
  4af61d:	lea    rdi,[rdi+rdi*2]
  4af621:	shl    rdi,0x6
  4af625:	mov    rax,QWORD PTR [rsp+0x138]
  4af62d:	add    rdi,rax
  4af630:	mov    QWORD PTR [rsp+0x190],rdi
  4af638:	mov    QWORD PTR [rsp+0x1b0],r8
  4af640:	lea    rdi,[r8+r8*2]
  4af644:	shl    rdi,0x6
  4af648:	add    rdi,rax
  4af64b:	mov    QWORD PTR [rsp+0x178],rdi
  4af653:	mov    QWORD PTR [rsp+0x198],r11
  4af65b:	lea    rdi,[r11+r11*2]
  4af65f:	shl    rdi,0x6
  4af663:	add    rdi,rax
  4af666:	mov    QWORD PTR [rsp+0x168],rdi
  4af66e:	mov    QWORD PTR [rsp+0x180],r13
  4af676:	lea    rdi,[r13*2+0x0]
  4af67e:	add    rdi,r13
  4af681:	shl    rdi,0x6
  4af685:	add    rdi,rax
  4af688:	mov    QWORD PTR [rsp+0x160],rdi
  4af690:	mov    QWORD PTR [rsp+0x140],rsi
  4af698:	neg    rsi
  4af69b:	mov    QWORD PTR [rsp+0x1b8],rsi
  4af6a3:	neg    ecx
  4af6a5:	movzx  eax,cx
  4af6a8:	mov    QWORD PTR [rsp+0x158],rax
  4af6b0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4af6b8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4af6bf:	mov    r8d,DWORD PTR [rsp+0xf8]
  4af6c7:	mov    rsi,QWORD PTR [r15+0x208]
  4af6ce:	mov    rcx,rdx
  4af6d1:	mov    edx,DWORD PTR [r15+0x218]
  4af6d8:	mov    edi,0x1
  4af6dd:	mov    QWORD PTR [rsp+0x78],r9
  4af6e2:	mov    QWORD PTR [rsp+0x80],r12
  4af6ea:	mov    QWORD PTR [rsp+0x1c0],r14
  4af6f2:	mov    QWORD PTR [rsp+0x88],r14
  4af6fa:	mov    QWORD PTR [rsp+0x90],rcx
  4af702:	mov    QWORD PTR [rsp+0xb0],rcx
  4af70a:	mov    rax,QWORD PTR [rsp+0xa8]
  4af712:	mov    r13,r9
  4af715:	mov    QWORD PTR [rsp+0x68],r12
  4af71a:	jmp    4af744 
  4af71c:	nop    DWORD PTR [rax+0x0]
  4af720:	test   r9b,r9b
  4af723:	jne    4afaff 
  4af729:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4af731:	add    rcx,rdi
  4af734:	inc    rcx
  4af737:	inc    rdi
  4af73a:	cmp    rcx,0x1
  4af73e:	je     4afab0 
  4af744:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4af74c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4af751:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af756:	mov    r9d,r10d
  4af759:	add    rcx,rsi
  4af75c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4af760:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4af766:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af76b:	mov    r9d,r11d
  4af76e:	add    rcx,rsi
  4af771:	mov    r11d,DWORD PTR [rcx+r9*4]
  4af775:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4af77b:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af780:	mov    r9d,ebp
  4af783:	add    rcx,rsi
  4af786:	mov    ebp,DWORD PTR [rcx+r9*4]
  4af78a:	mov    rcx,QWORD PTR [rsp+0x98]
  4af792:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4af797:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af79c:	mov    r8d,r8d
  4af79f:	add    rcx,rsi
  4af7a2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4af7a6:	cmp    r8d,edx
  4af7a9:	jae    4af7c0 
  4af7ab:	cmp    ebp,edx
  4af7ad:	jae    4af7c0 
  4af7af:	cmp    r10d,edx
  4af7b2:	jae    4af7c0 
  4af7b4:	cmp    r11d,edx
  4af7b7:	jb     4af729 
  4af7bd:	nop    DWORD PTR [rax]
  4af7c0:	cmp    r10d,edx
  4af7c3:	jae    4af7e0 
  4af7c5:	xor    r9d,r9d
  4af7c8:	cmp    r11d,DWORD PTR [r15+0x218]
  4af7cf:	jae    4af87f 
  4af7d5:	jmp    4af8f5 
  4af7da:	nop    WORD PTR [rax+rax*1+0x0]
  4af7e0:	mov    r14,QWORD PTR [rsp+0x58]
  4af7e5:	cmp    r14,rbx
  4af7e8:	jae    4afe9e 
  4af7ee:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4af7f6:	mov    r9,QWORD PTR [rcx+0x8]
  4af7fa:	mov    rcx,QWORD PTR [rax+r14*8]
  4af7fe:	lea    r12,[rcx+0x1]
  4af802:	mov    QWORD PTR [rax+r14*8],r12
  4af806:	cmp    rcx,0x18
  4af80a:	jae    4afe84 
  4af810:	sub    r9d,DWORD PTR [rsp+0xb0]
  4af818:	add    r9d,edi
  4af81b:	mov    r14,QWORD PTR [rsp+0x190]
  4af823:	mov    DWORD PTR [r14+rcx*8],r10d
  4af827:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4af82d:	cmp    r12,0x18
  4af831:	jne    4af86e 
  4af833:	mov    r9b,0x1
  4af836:	mov    ecx,0x1
  4af83b:	mov    QWORD PTR [rsp+0x88],rcx
  4af843:	mov    QWORD PTR [rsp+0x90],0x0
  4af84f:	mov    QWORD PTR [rsp+0xb0],0x0
  4af85b:	mov    r12,QWORD PTR [rsp+0x68]
  4af860:	cmp    r11d,DWORD PTR [r15+0x218]
  4af867:	jae    4af87f 
  4af869:	jmp    4af8f5 
  4af86e:	xor    r9d,r9d
  4af871:	mov    r12,QWORD PTR [rsp+0x68]
  4af876:	cmp    r11d,DWORD PTR [r15+0x218]
  4af87d:	jb     4af8f5 
  4af87f:	mov    r14,QWORD PTR [rsp+0x1b0]
  4af887:	cmp    r14,rbx
  4af88a:	jae    4afe99 
  4af890:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4af898:	mov    r13,QWORD PTR [rcx+0x8]
  4af89c:	mov    rcx,QWORD PTR [rax+r14*8]
  4af8a0:	lea    r12,[rcx+0x1]
  4af8a4:	mov    QWORD PTR [rax+r14*8],r12
  4af8a8:	cmp    rcx,0x17
  4af8ac:	ja     4afe84 
  4af8b2:	sub    r13d,DWORD PTR [rsp+0x8]
  4af8b7:	add    r13d,edi
  4af8ba:	mov    r14,QWORD PTR [rsp+0x178]
  4af8c2:	mov    DWORD PTR [r14+rcx*8],r11d
  4af8c6:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4af8cc:	cmp    r12,0x18
  4af8d0:	mov    r13,QWORD PTR [rsp+0x60]
  4af8d5:	mov    r12,QWORD PTR [rsp+0x68]
  4af8da:	jne    4af8f5 
  4af8dc:	mov    r9b,0x1
  4af8df:	mov    ecx,0x1
  4af8e4:	mov    QWORD PTR [rsp+0x80],rcx
  4af8ec:	mov    QWORD PTR [rsp+0x8],0x0
  4af8f5:	cmp    ebp,DWORD PTR [r15+0x218]
  4af8fc:	jb     4af971 
  4af8fe:	mov    r14,QWORD PTR [rsp+0x198]
  4af906:	cmp    r14,rbx
  4af909:	jae    4afe99 
  4af90f:	mov    rcx,QWORD PTR [rsp+0x188]
  4af917:	mov    r13,QWORD PTR [rcx+0x8]
  4af91b:	mov    rcx,QWORD PTR [rax+r14*8]
  4af91f:	lea    r12,[rcx+0x1]
  4af923:	mov    QWORD PTR [rax+r14*8],r12
  4af927:	cmp    rcx,0x17
  4af92b:	ja     4afe84 
  4af931:	sub    r13d,DWORD PTR [rsp+0x10]
  4af936:	add    r13d,edi
  4af939:	mov    r14,QWORD PTR [rsp+0x168]
  4af941:	mov    DWORD PTR [r14+rcx*8],ebp
  4af945:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4af94b:	cmp    r12,0x18
  4af94f:	mov    r13,QWORD PTR [rsp+0x60]
  4af954:	mov    r12,QWORD PTR [rsp+0x68]
  4af959:	jne    4af971 
  4af95b:	mov    r9b,0x1
  4af95e:	mov    ecx,0x1
  4af963:	mov    QWORD PTR [rsp+0x78],rcx
  4af968:	mov    QWORD PTR [rsp+0x10],0x0
  4af971:	cmp    r8d,DWORD PTR [r15+0x218]
  4af978:	jb     4af720 
  4af97e:	mov    r14,QWORD PTR [rsp+0x180]
  4af986:	cmp    r14,rbx
  4af989:	jae    4afe99 
  4af98f:	mov    rcx,QWORD PTR [rsp+0x170]
  4af997:	mov    r13,QWORD PTR [rcx+0x8]
  4af99b:	mov    rcx,QWORD PTR [rax+r14*8]
  4af99f:	lea    r12,[rcx+0x1]
  4af9a3:	mov    QWORD PTR [rax+r14*8],r12
  4af9a7:	cmp    rcx,0x17
  4af9ab:	ja     4afe84 
  4af9b1:	mov    rax,QWORD PTR [rsp+0x158]
  4af9b9:	add    eax,edi
  4af9bb:	add    r13d,eax
  4af9be:	mov    rax,QWORD PTR [rsp+0x160]
  4af9c6:	mov    DWORD PTR [rax+rcx*8],r8d
  4af9ca:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4af9d0:	cmp    r12,0x18
  4af9d4:	mov    rax,QWORD PTR [rsp+0xa8]
  4af9dc:	mov    r13,QWORD PTR [rsp+0x60]
  4af9e1:	mov    r12,QWORD PTR [rsp+0x68]
  4af9e6:	jne    4af720 
  4af9ec:	mov    r14,QWORD PTR [rsp+0x88]
  4af9f4:	mov    QWORD PTR [rsp+0x18],r14
  4af9f9:	mov    rdx,QWORD PTR [rsp+0x90]
  4afa01:	mov    QWORD PTR [rsp+0x20],rdx
  4afa06:	mov    rax,QWORD PTR [rsp+0x8]
  4afa0b:	mov    QWORD PTR [rsp+0x30],rax
  4afa10:	mov    r12,QWORD PTR [rsp+0x80]
  4afa18:	mov    QWORD PTR [rsp+0x28],r12
  4afa1d:	mov    rcx,QWORD PTR [rsp+0x10]
  4afa22:	mov    QWORD PTR [rsp+0x40],rcx
  4afa27:	mov    rsi,QWORD PTR [rsp+0x78]
  4afa2c:	mov    QWORD PTR [rsp+0x38],rsi
  4afa31:	mov    QWORD PTR [rsp+0x48],0x1
  4afa3a:	mov    QWORD PTR [rsp+0x50],0x0
  4afa43:	mov    eax,0x1
  4afa48:	mov    QWORD PTR [rsp+0x98],rax
  4afa50:	jmp    4afb44 
  4afa55:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afa60:	xor    edi,edi
  4afa62:	mov    rcx,QWORD PTR [rsp+0x10]
  4afa67:	mov    esi,DWORD PTR [rsp+0x74]
  4afa6b:	test   rdx,rdx
  4afa6e:	jne    4afb92 
  4afa74:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afa80:	test   r8,r8
  4afa83:	jne    4afbb4 
  4afa89:	test   rcx,rcx
  4afa8c:	jne    4afbd9 
  4afa92:	mov    rdx,QWORD PTR [rsp+0x50]
  4afa97:	test   rdx,rdx
  4afa9a:	jne    4afc08 
  4afaa0:	jmp    4af215 
  4afaa5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afab0:	mov    r14,QWORD PTR [rsp+0x88]
  4afab8:	mov    QWORD PTR [rsp+0x18],r14
  4afabd:	mov    rdx,QWORD PTR [rsp+0x90]
  4afac5:	mov    QWORD PTR [rsp+0x20],rdx
  4afaca:	mov    rax,QWORD PTR [rsp+0x8]
  4afacf:	mov    QWORD PTR [rsp+0x30],rax
  4afad4:	mov    r12,QWORD PTR [rsp+0x80]
  4afadc:	mov    QWORD PTR [rsp+0x28],r12
  4afae1:	mov    rcx,QWORD PTR [rsp+0x10]
  4afae6:	mov    QWORD PTR [rsp+0x40],rcx
  4afaeb:	mov    rsi,QWORD PTR [rsp+0x78]
  4afaf0:	mov    QWORD PTR [rsp+0x38],rsi
  4afaf5:	mov    rdi,QWORD PTR [rsp+0x140]
  4afafd:	jmp    4afb44 
  4afaff:	mov    r14,QWORD PTR [rsp+0x88]
  4afb07:	mov    QWORD PTR [rsp+0x18],r14
  4afb0c:	mov    rdx,QWORD PTR [rsp+0x90]
  4afb14:	mov    QWORD PTR [rsp+0x20],rdx
  4afb19:	mov    rax,QWORD PTR [rsp+0x8]
  4afb1e:	mov    QWORD PTR [rsp+0x30],rax
  4afb23:	mov    r12,QWORD PTR [rsp+0x80]
  4afb2b:	mov    QWORD PTR [rsp+0x28],r12
  4afb30:	mov    rcx,QWORD PTR [rsp+0x10]
  4afb35:	mov    QWORD PTR [rsp+0x40],rcx
  4afb3a:	mov    rsi,QWORD PTR [rsp+0x78]
  4afb3f:	mov    QWORD PTR [rsp+0x38],rsi
  4afb44:	mov    DWORD PTR [rsp+0xc8],r10d
  4afb4c:	mov    DWORD PTR [rsp+0xd8],r11d
  4afb54:	mov    DWORD PTR [rsp+0xe8],ebp
  4afb5b:	mov    DWORD PTR [rsp+0xf8],r8d
  4afb63:	mov    QWORD PTR [rsp+0x60],rsi
  4afb68:	mov    esi,DWORD PTR [rsp+0x74]
  4afb6c:	mov    r13,QWORD PTR [rsp+0x130]
  4afb74:	mov    r11,QWORD PTR [rsp+0x150]
  4afb7c:	mov    rbp,QWORD PTR [rsp+0x148]
  4afb84:	mov    r8,QWORD PTR [rsp+0x8]
  4afb89:	test   rdx,rdx
  4afb8c:	je     4afa80 
  4afb92:	mov    rax,rdx
  4afb95:	sub    rax,rdi
  4afb98:	jb     4afe4f 
  4afb9e:	add    r14,rdi
  4afba1:	mov    QWORD PTR [rsp+0x18],r14
  4afba6:	mov    QWORD PTR [rsp+0x20],rax
  4afbab:	test   r8,r8
  4afbae:	je     4afa89 
  4afbb4:	mov    rax,r8
  4afbb7:	mov    rdx,r8
  4afbba:	sub    rax,rdi
  4afbbd:	jb     4afe4f 
  4afbc3:	add    r12,rdi
  4afbc6:	mov    QWORD PTR [rsp+0x28],r12
  4afbcb:	mov    QWORD PTR [rsp+0x30],rax
  4afbd0:	test   rcx,rcx
  4afbd3:	je     4afa92 
  4afbd9:	mov    rax,rcx
  4afbdc:	mov    rdx,rcx
  4afbdf:	sub    rax,rdi
  4afbe2:	jb     4afe4f 
  4afbe8:	mov    rcx,QWORD PTR [rsp+0x60]
  4afbed:	add    rcx,rdi
  4afbf0:	mov    QWORD PTR [rsp+0x38],rcx
  4afbf5:	mov    QWORD PTR [rsp+0x40],rax
  4afbfa:	mov    rdx,QWORD PTR [rsp+0x50]
  4afbff:	test   rdx,rdx
  4afc02:	je     4af215 
  4afc08:	mov    rax,rdx
  4afc0b:	sub    rax,rdi
  4afc0e:	jb     4afe4f 
  4afc14:	mov    r14,QWORD PTR [rsp+0x98]
  4afc1c:	add    r14,rdi
  4afc1f:	mov    QWORD PTR [rsp+0x48],r14
  4afc24:	mov    QWORD PTR [rsp+0x50],rax
  4afc29:	jmp    4af215 
  4afc2e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4afc36:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4afc3e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4afc46:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4afc4e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4afc56:	movups XMMWORD PTR [rsp+0x220],xmm2
  4afc5e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4afc66:	movups XMMWORD PTR [rsp+0x200],xmm0
  4afc6e:	mov    QWORD PTR [rsp+0x240],0x0
  4afc7a:	xor    r12d,r12d
  4afc7d:	jmp    4afc8d 
  4afc7f:	nop
  4afc80:	inc    r12
  4afc83:	cmp    r12,0x4
  4afc87:	je     4afe3d 
  4afc8d:	mov    rax,r12
  4afc90:	shl    rax,0x4
  4afc94:	lea    rdx,[rsp+0x200]
  4afc9c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4afca0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4afca4:	mov    QWORD PTR [rsp+0xb8],r12
  4afcac:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4afcb1:	cmp    r8,0x40
  4afcb5:	jb     4afd70 
  4afcbb:	mov    rsi,QWORD PTR [r15+0x2b0]
  4afcc2:	add    rsi,QWORD PTR [r15+0x270]
  4afcc9:	mov    rdi,r8
  4afccc:	shr    rdi,0x2
  4afcd0:	cmp    rsi,rdi
  4afcd3:	ja     4afd79 
  4afcd9:	cmp    QWORD PTR [r15+0x298],0x0
  4afce1:	jne    4afd79 
  4afce7:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4afcef:	mov    QWORD PTR [rsp+0x1c8],rdi
  4afcf7:	cmp    rdi,rbx
  4afcfa:	jae    4afeb3 
  4afd00:	shl    rdi,0x4
  4afd04:	mov    rax,QWORD PTR [rsp+0xa0]
  4afd0c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4afd10:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4afd15:	mov    rcx,rdx
  4afd18:	sub    rcx,r8
  4afd1b:	lea    rax,[rsp+0x120]
  4afd23:	mov    QWORD PTR [rsp+0x1d0],rax
  4afd2b:	lea    rax,[rsp+0xb8]
  4afd33:	mov    QWORD PTR [rsp+0x1d8],rax
  4afd3b:	lea    rax,[rsp+0x1c8]
  4afd43:	mov    QWORD PTR [rsp+0x1e0],rax
  4afd4b:	mov    QWORD PTR [rsp+0x1e8],r15
  4afd53:	mov    rdi,r15
  4afd56:	lea    r8,[rsp+0x1d0]
  4afd5e:	lea    r9,[rip+0x1e77db]        # 697540 
  4afd65:	call   60fe50 
  4afd6a:	jmp    4afc80 
  4afd6f:	nop
  4afd70:	test   r8,r8
  4afd73:	je     4afc80 
  4afd79:	add    rax,rsp
  4afd7c:	add    rax,0x18
  4afd80:	mov    rsi,QWORD PTR [rax]
  4afd83:	mov    r9d,0x1
  4afd89:	nop    DWORD PTR [rax+0x0]
  4afd90:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4afd96:	movzx  eax,WORD PTR [rcx+rax*2]
  4afd9a:	add    rax,QWORD PTR [rcx+0x208]
  4afda1:	mov    edx,edx
  4afda3:	mov    edx,DWORD PTR [rax+rdx*4]
  4afda6:	cmp    edx,DWORD PTR [r15+0x218]
  4afdad:	jb     4afe2c 
  4afdaf:	mov    rax,QWORD PTR [rsp+0xb8]
  4afdb7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4afdbf:	cmp    rdi,rbx
  4afdc2:	jae    4afe74 
  4afdc8:	mov    r10,rdi
  4afdcb:	shl    r10,0x4
  4afdcf:	mov    r11,QWORD PTR [rsp+0xa0]
  4afdd7:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4afddc:	shl    rax,0x4
  4afde0:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4afde5:	mov    r14,QWORD PTR [rsp+0x120]
  4afded:	mov    r11,QWORD PTR [rsp+0x128]
  4afdf5:	mov    rax,QWORD PTR [r14+rdi*8]
  4afdf9:	lea    r13,[rax+0x1]
  4afdfd:	mov    QWORD PTR [r14+rdi*8],r13
  4afe01:	cmp    rax,0x18
  4afe05:	jae    4afe5f 
  4afe07:	sub    r10d,ebp
  4afe0a:	add    r10d,r9d
  4afe0d:	lea    rdi,[rdi+rdi*2]
  4afe11:	shl    rdi,0x6
  4afe15:	add    r11,rdi
  4afe18:	mov    DWORD PTR [r11+rax*8],edx
  4afe1c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4afe22:	cmp    r13,0x18
  4afe26:	je     4afc80 
  4afe2c:	cmp    r8,r9
  4afe2f:	je     4afc80 
  4afe35:	inc    r9
  4afe38:	jmp    4afd90 
  4afe3d:	add    rsp,0x248
  4afe44:	pop    rbx
  4afe45:	pop    r12
  4afe47:	pop    r13
  4afe49:	pop    r14
  4afe4b:	pop    r15
  4afe4d:	pop    rbp
  4afe4e:	ret
  4afe4f:	lea    rcx,[rip+0x1e75f2]        # 697448 
  4afe56:	mov    rsi,rdx
  4afe59:	call   QWORD PTR [rip+0x1f0909]        # 6a0768 
  4afe5f:	lea    rdx,[rip+0x1e99a2]        # 699808 
  4afe66:	mov    esi,0x18
  4afe6b:	mov    rdi,rax
  4afe6e:	call   QWORD PTR [rip+0x1f08bc]        # 6a0730 
  4afe74:	lea    rdx,[rip+0x1e98fd]        # 699778 
  4afe7b:	mov    rsi,rbx
  4afe7e:	call   QWORD PTR [rip+0x1f08ac]        # 6a0730 
  4afe84:	lea    rdx,[rip+0x1e997d]        # 699808 
  4afe8b:	mov    esi,0x18
  4afe90:	mov    rdi,rcx
  4afe93:	call   QWORD PTR [rip+0x1f0897]        # 6a0730 
  4afe99:	mov    QWORD PTR [rsp+0x58],r14
  4afe9e:	lea    rdx,[rip+0x1e98d3]        # 699778 
  4afea5:	mov    rdi,QWORD PTR [rsp+0x58]
  4afeaa:	mov    rsi,rbx
  4afead:	call   QWORD PTR [rip+0x1f087d]        # 6a0730 
  4afeb3:	lea    rdx,[rip+0x1e75a6]        # 697460 
  4afeba:	mov    rsi,rbx
  4afebd:	call   QWORD PTR [rip+0x1f086d]        # 6a0730 
  4afec3:	lea    r8,[rip+0x1eca2e]        # 69c8f8 
  4afeca:	mov    rsi,rcx
  4afecd:	mov    rdx,rax
  4afed0:	call   QWORD PTR [rip+0x1f09f2]        # 6a08c8 
  4afed6:	lea    r8,[rip+0x1eca33]        # 69c910 
  4afedd:	mov    rsi,rcx
  4afee0:	call   QWORD PTR [rip+0x1f09e2]        # 6a08c8 
