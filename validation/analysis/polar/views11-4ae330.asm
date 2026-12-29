
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

00000000004ae330 :
  4ae330:	push   rbp
  4ae331:	push   r15
  4ae333:	push   r14
  4ae335:	push   r13
  4ae337:	push   r12
  4ae339:	push   rbx
  4ae33a:	sub    rsp,0x248
  4ae341:	mov    rbx,rcx
  4ae344:	mov    rbp,rdx
  4ae347:	mov    r15,rdi
  4ae34a:	mov    QWORD PTR [rsp+0xa8],r8
  4ae352:	mov    QWORD PTR [rsp+0x120],r8
  4ae35a:	mov    QWORD PTR [rsp+0x138],r9
  4ae362:	mov    QWORD PTR [rsp+0x128],r9
  4ae36a:	mov    QWORD PTR [rsp+0xc0],rdi
  4ae372:	mov    DWORD PTR [rsp+0xc8],0x0
  4ae37d:	mov    QWORD PTR [rsp+0xd0],rdi
  4ae385:	mov    DWORD PTR [rsp+0xd8],0x0
  4ae390:	mov    QWORD PTR [rsp+0xe0],rdi
  4ae398:	mov    DWORD PTR [rsp+0xe8],0x0
  4ae3a3:	mov    QWORD PTR [rsp+0xf0],rdi
  4ae3ab:	mov    DWORD PTR [rsp+0xf8],0x0
  4ae3b6:	pxor   xmm0,xmm0
  4ae3ba:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ae3c3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4ae3cc:	mov    QWORD PTR [rsp+0x18],0x1
  4ae3d5:	mov    QWORD PTR [rsp+0x20],0x0
  4ae3de:	mov    QWORD PTR [rsp+0x28],0x1
  4ae3e7:	mov    QWORD PTR [rsp+0x30],0x0
  4ae3f0:	mov    QWORD PTR [rsp+0x38],0x1
  4ae3f9:	mov    QWORD PTR [rsp+0x40],0x0
  4ae402:	mov    QWORD PTR [rsp+0x48],0x1
  4ae40b:	mov    QWORD PTR [rsp+0x50],0x0
  4ae414:	mov    r13,rcx
  4ae417:	shl    r13,0x4
  4ae41b:	add    r13,rdx
  4ae41e:	xor    r11d,r11d
  4ae421:	mov    QWORD PTR [rsp+0xa0],rdx
  4ae429:	mov    DWORD PTR [rsp+0x74],esi
  4ae42d:	mov    QWORD PTR [rsp+0x130],r13
  4ae435:	test   sil,0x1
  4ae439:	je     4ae670 
  4ae43f:	mov    eax,0x4
  4ae444:	xor    r12d,r12d
  4ae447:	movabs rsi,0x8080808080808080
  4ae451:	lea    r8,[r12*8+0x4]
  4ae459:	inc    r12
  4ae45c:	neg    rax
  4ae45f:	nop
  4ae460:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ae466:	je     4ae493 
  4ae468:	add    r8,0x8
  4ae46c:	lea    rcx,[rax+r12*1]
  4ae470:	inc    rcx
  4ae473:	inc    r12
  4ae476:	cmp    rcx,0x1
  4ae47a:	jne    4ae460 
  4ae47c:	jmp    4ae750 
  4ae481:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae490:	inc    r11
  4ae493:	cmp    rbp,r13
  4ae496:	je     4aee4e 
  4ae49c:	mov    rax,rbp
  4ae49f:	add    rbp,0x10
  4ae4a3:	mov    rcx,QWORD PTR [rax+0x8]
  4ae4a7:	lea    rdx,[rcx-0x1]
  4ae4ab:	cmp    rdx,0xffe
  4ae4b2:	ja     4ae490 
  4ae4b4:	mov    rdi,QWORD PTR [rax]
  4ae4b7:	cmp    BYTE PTR [rdi],0x0
  4ae4ba:	js     4ae65e 
  4ae4c0:	mov    r14,r11
  4ae4c3:	mov    edx,ecx
  4ae4c5:	and    edx,0xfc0
  4ae4cb:	lea    r9,[rdi+rdx*1]
  4ae4cf:	test   rdx,rdx
  4ae4d2:	je     4ae522 
  4ae4d4:	xor    eax,eax
  4ae4d6:	cs nop WORD PTR [rax+rax*1+0x0]
  4ae4e0:	lea    r10,[rdi+rax*1]
  4ae4e4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ae4e9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ae4ef:	por    xmm1,xmm0
  4ae4f3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ae4f9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ae4ff:	por    xmm2,xmm0
  4ae503:	por    xmm2,xmm1
  4ae507:	pmovmskb r11d,xmm2
  4ae50c:	test   r11d,r11d
  4ae50f:	jne    4ae600 
  4ae515:	add    rax,0x40
  4ae519:	add    r10,0x40
  4ae51d:	cmp    r10,r9
  4ae520:	jne    4ae4e0 
  4ae522:	mov    rax,rcx
  4ae525:	and    rax,0x38
  4ae529:	mov    r11,r14
  4ae52c:	je     4ae553 
  4ae52e:	xor    r10d,r10d
  4ae531:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae540:	test   QWORD PTR [r9+r10*1],rsi
  4ae544:	jne    4ae5d7 
  4ae54a:	add    r10,0x8
  4ae54e:	cmp    rax,r10
  4ae551:	jne    4ae540 
  4ae553:	mov    r10d,ecx
  4ae556:	and    r10d,0x7
  4ae55a:	je     4ae490 
  4ae560:	cmp    BYTE PTR [r9+rax*1],0x0
  4ae565:	js     4ae5d7 
  4ae567:	cmp    r10d,0x1
  4ae56b:	je     4ae490 
  4ae571:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ae577:	js     4ae5d7 
  4ae579:	cmp    r10d,0x2
  4ae57d:	je     4ae490 
  4ae583:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ae589:	js     4ae5d7 
  4ae58b:	cmp    r10d,0x3
  4ae58f:	je     4ae490 
  4ae595:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ae59b:	js     4ae5d7 
  4ae59d:	cmp    r10d,0x4
  4ae5a1:	je     4ae490 
  4ae5a7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ae5ad:	js     4ae5d7 
  4ae5af:	cmp    r10d,0x5
  4ae5b3:	je     4ae490 
  4ae5b9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ae5bf:	js     4ae5d7 
  4ae5c1:	cmp    r10d,0x6
  4ae5c5:	je     4ae490 
  4ae5cb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ae5d1:	jns    4ae490 
  4ae5d7:	test   rdx,rdx
  4ae5da:	je     4ae5eb 
  4ae5dc:	cmp    rdx,rcx
  4ae5df:	je     4ae5eb 
  4ae5e1:	cmp    BYTE PTR [r9],0xc0
  4ae5e5:	jl     4af0f6 
  4ae5eb:	and    ecx,0x3f
  4ae5ee:	mov    r10,r9
  4ae5f1:	jmp    4ae621 
  4ae5f3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae600:	test   rax,rax
  4ae603:	mov    r11,r14
  4ae606:	je     4ae61e 
  4ae608:	cmp    rcx,rax
  4ae60b:	jbe    4ae618 
  4ae60d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ae611:	jge    4ae61e 
  4ae613:	jmp    4af0e3 
  4ae618:	jne    4af0e3 
  4ae61e:	sub    rcx,rax
  4ae621:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ae62d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4ae635:	inc    r11
  4ae638:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4ae63d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4ae642:	cmp    r12,0x5
  4ae646:	mov    eax,0x4
  4ae64b:	cmovae rax,r12
  4ae64f:	cmp    r12,0x3
  4ae653:	jbe    4ae451 
  4ae659:	jmp    4ae750 
  4ae65e:	mov    r10,rdi
  4ae661:	jmp    4ae621 
  4ae663:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae670:	mov    edx,0x4
  4ae675:	xor    eax,eax
  4ae677:	lea    rcx,[rax*8+0x4]
  4ae67f:	inc    rax
  4ae682:	neg    rdx
  4ae685:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae690:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4ae696:	je     4ae6c0 
  4ae698:	add    rcx,0x8
  4ae69c:	lea    rdi,[rdx+rax*1]
  4ae6a0:	inc    rdi
  4ae6a3:	inc    rax
  4ae6a6:	cmp    rdi,0x1
  4ae6aa:	jne    4ae690 
  4ae6ac:	jmp    4ae750 
  4ae6b1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae6c0:	cmp    rbp,r13
  4ae6c3:	je     4aee4e 
  4ae6c9:	mov    r9,r11
  4ae6cc:	mov    rdi,rbp
  4ae6cf:	nop
  4ae6d0:	mov    rdx,QWORD PTR [rdi+0x8]
  4ae6d4:	lea    r8,[rdx-0x1]
  4ae6d8:	cmp    r8,0xffe
  4ae6df:	jbe    4ae700 
  4ae6e1:	add    rdi,0x10
  4ae6e5:	inc    r9
  4ae6e8:	cmp    rdi,r13
  4ae6eb:	jne    4ae6d0 
  4ae6ed:	jmp    4aee4e 
  4ae6f2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae700:	mov    r8,QWORD PTR [rdi]
  4ae703:	lea    r11,[r9+0x1]
  4ae707:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4ae712:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4ae71a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4ae71f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4ae724:	cmp    rax,0x5
  4ae728:	mov    edx,0x4
  4ae72d:	cmovae rdx,rax
  4ae731:	lea    rbp,[rdi+0x10]
  4ae735:	cmp    rax,0x3
  4ae739:	jbe    4ae677 
  4ae73f:	inc    r9
  4ae742:	add    rdi,0x10
  4ae746:	mov    r11,r9
  4ae749:	mov    rbp,rdi
  4ae74c:	nop    DWORD PTR [rax+0x0]
  4ae750:	mov    r14,QWORD PTR [rsp+0x18]
  4ae755:	mov    rdx,QWORD PTR [rsp+0x20]
  4ae75a:	mov    r12,QWORD PTR [rsp+0x28]
  4ae75f:	mov    r8,QWORD PTR [rsp+0x30]
  4ae764:	mov    r9,QWORD PTR [rsp+0x38]
  4ae769:	mov    rdi,QWORD PTR [rsp+0x40]
  4ae76e:	mov    rax,QWORD PTR [rsp+0x48]
  4ae773:	mov    QWORD PTR [rsp+0x98],rax
  4ae77b:	cmp    rdx,r8
  4ae77e:	mov    rsi,r8
  4ae781:	cmovb  rsi,rdx
  4ae785:	mov    rcx,QWORD PTR [rsp+0x50]
  4ae78a:	cmp    rsi,rdi
  4ae78d:	mov    QWORD PTR [rsp+0x10],rdi
  4ae792:	cmovae rsi,rdi
  4ae796:	cmp    rsi,rcx
  4ae799:	cmovae rsi,rcx
  4ae79d:	test   rsi,rsi
  4ae7a0:	mov    QWORD PTR [rsp+0x60],r9
  4ae7a5:	je     4aec80 
  4ae7ab:	mov    QWORD PTR [rsp+0x8],r8
  4ae7b0:	mov    QWORD PTR [rsp+0x148],rbp
  4ae7b8:	mov    QWORD PTR [rsp+0x150],r11
  4ae7c0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4ae7c8:	mov    rdi,QWORD PTR [rsp+0x100]
  4ae7d0:	mov    r8,QWORD PTR [rsp+0x108]
  4ae7d8:	mov    r11,rdi
  4ae7db:	shl    r11,0x4
  4ae7df:	mov    rax,QWORD PTR [rsp+0xa0]
  4ae7e7:	add    r11,rax
  4ae7ea:	mov    QWORD PTR [rsp+0x1a8],r11
  4ae7f2:	mov    r11,r8
  4ae7f5:	shl    r11,0x4
  4ae7f9:	add    r11,rax
  4ae7fc:	mov    QWORD PTR [rsp+0x1a0],r11
  4ae804:	mov    r11,QWORD PTR [rsp+0x110]
  4ae80c:	mov    r13,r11
  4ae80f:	shl    r13,0x4
  4ae813:	add    r13,rax
  4ae816:	mov    QWORD PTR [rsp+0x188],r13
  4ae81e:	mov    r13,QWORD PTR [rsp+0x118]
  4ae826:	mov    rbp,r13
  4ae829:	shl    rbp,0x4
  4ae82d:	add    rbp,rax
  4ae830:	mov    QWORD PTR [rsp+0x170],rbp
  4ae838:	mov    QWORD PTR [rsp+0x58],rdi
  4ae83d:	lea    rdi,[rdi+rdi*2]
  4ae841:	shl    rdi,0x6
  4ae845:	mov    rax,QWORD PTR [rsp+0x138]
  4ae84d:	add    rdi,rax
  4ae850:	mov    QWORD PTR [rsp+0x190],rdi
  4ae858:	mov    QWORD PTR [rsp+0x1b0],r8
  4ae860:	lea    rdi,[r8+r8*2]
  4ae864:	shl    rdi,0x6
  4ae868:	add    rdi,rax
  4ae86b:	mov    QWORD PTR [rsp+0x178],rdi
  4ae873:	mov    QWORD PTR [rsp+0x198],r11
  4ae87b:	lea    rdi,[r11+r11*2]
  4ae87f:	shl    rdi,0x6
  4ae883:	add    rdi,rax
  4ae886:	mov    QWORD PTR [rsp+0x168],rdi
  4ae88e:	mov    QWORD PTR [rsp+0x180],r13
  4ae896:	lea    rdi,[r13*2+0x0]
  4ae89e:	add    rdi,r13
  4ae8a1:	shl    rdi,0x6
  4ae8a5:	add    rdi,rax
  4ae8a8:	mov    QWORD PTR [rsp+0x160],rdi
  4ae8b0:	mov    QWORD PTR [rsp+0x140],rsi
  4ae8b8:	neg    rsi
  4ae8bb:	mov    QWORD PTR [rsp+0x1b8],rsi
  4ae8c3:	neg    ecx
  4ae8c5:	movzx  eax,cx
  4ae8c8:	mov    QWORD PTR [rsp+0x158],rax
  4ae8d0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4ae8d8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4ae8df:	mov    r8d,DWORD PTR [rsp+0xf8]
  4ae8e7:	mov    rsi,QWORD PTR [r15+0x208]
  4ae8ee:	mov    rcx,rdx
  4ae8f1:	mov    edx,DWORD PTR [r15+0x218]
  4ae8f8:	mov    edi,0x1
  4ae8fd:	mov    QWORD PTR [rsp+0x78],r9
  4ae902:	mov    QWORD PTR [rsp+0x80],r12
  4ae90a:	mov    QWORD PTR [rsp+0x1c0],r14
  4ae912:	mov    QWORD PTR [rsp+0x88],r14
  4ae91a:	mov    QWORD PTR [rsp+0x90],rcx
  4ae922:	mov    QWORD PTR [rsp+0xb0],rcx
  4ae92a:	mov    rax,QWORD PTR [rsp+0xa8]
  4ae932:	mov    r13,r9
  4ae935:	mov    QWORD PTR [rsp+0x68],r12
  4ae93a:	jmp    4ae964 
  4ae93c:	nop    DWORD PTR [rax+0x0]
  4ae940:	test   r9b,r9b
  4ae943:	jne    4aed1f 
  4ae949:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4ae951:	add    rcx,rdi
  4ae954:	inc    rcx
  4ae957:	inc    rdi
  4ae95a:	cmp    rcx,0x1
  4ae95e:	je     4aecd0 
  4ae964:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4ae96c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ae971:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae976:	mov    r9d,r10d
  4ae979:	add    rcx,rsi
  4ae97c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4ae980:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4ae986:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae98b:	mov    r9d,r11d
  4ae98e:	add    rcx,rsi
  4ae991:	mov    r11d,DWORD PTR [rcx+r9*4]
  4ae995:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4ae99b:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae9a0:	mov    r9d,ebp
  4ae9a3:	add    rcx,rsi
  4ae9a6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4ae9aa:	mov    rcx,QWORD PTR [rsp+0x98]
  4ae9b2:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ae9b7:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae9bc:	mov    r8d,r8d
  4ae9bf:	add    rcx,rsi
  4ae9c2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4ae9c6:	cmp    r8d,edx
  4ae9c9:	jae    4ae9e0 
  4ae9cb:	cmp    ebp,edx
  4ae9cd:	jae    4ae9e0 
  4ae9cf:	cmp    r10d,edx
  4ae9d2:	jae    4ae9e0 
  4ae9d4:	cmp    r11d,edx
  4ae9d7:	jb     4ae949 
  4ae9dd:	nop    DWORD PTR [rax]
  4ae9e0:	cmp    r10d,edx
  4ae9e3:	jae    4aea00 
  4ae9e5:	xor    r9d,r9d
  4ae9e8:	cmp    r11d,DWORD PTR [r15+0x218]
  4ae9ef:	jae    4aea9f 
  4ae9f5:	jmp    4aeb15 
  4ae9fa:	nop    WORD PTR [rax+rax*1+0x0]
  4aea00:	mov    r14,QWORD PTR [rsp+0x58]
  4aea05:	cmp    r14,rbx
  4aea08:	jae    4af0be 
  4aea0e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4aea16:	mov    r9,QWORD PTR [rcx+0x8]
  4aea1a:	mov    rcx,QWORD PTR [rax+r14*8]
  4aea1e:	lea    r12,[rcx+0x1]
  4aea22:	mov    QWORD PTR [rax+r14*8],r12
  4aea26:	cmp    rcx,0x18
  4aea2a:	jae    4af0a4 
  4aea30:	sub    r9d,DWORD PTR [rsp+0xb0]
  4aea38:	add    r9d,edi
  4aea3b:	mov    r14,QWORD PTR [rsp+0x190]
  4aea43:	mov    DWORD PTR [r14+rcx*8],r10d
  4aea47:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4aea4d:	cmp    r12,0x18
  4aea51:	jne    4aea8e 
  4aea53:	mov    r9b,0x1
  4aea56:	mov    ecx,0x1
  4aea5b:	mov    QWORD PTR [rsp+0x88],rcx
  4aea63:	mov    QWORD PTR [rsp+0x90],0x0
  4aea6f:	mov    QWORD PTR [rsp+0xb0],0x0
  4aea7b:	mov    r12,QWORD PTR [rsp+0x68]
  4aea80:	cmp    r11d,DWORD PTR [r15+0x218]
  4aea87:	jae    4aea9f 
  4aea89:	jmp    4aeb15 
  4aea8e:	xor    r9d,r9d
  4aea91:	mov    r12,QWORD PTR [rsp+0x68]
  4aea96:	cmp    r11d,DWORD PTR [r15+0x218]
  4aea9d:	jb     4aeb15 
  4aea9f:	mov    r14,QWORD PTR [rsp+0x1b0]
  4aeaa7:	cmp    r14,rbx
  4aeaaa:	jae    4af0b9 
  4aeab0:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4aeab8:	mov    r13,QWORD PTR [rcx+0x8]
  4aeabc:	mov    rcx,QWORD PTR [rax+r14*8]
  4aeac0:	lea    r12,[rcx+0x1]
  4aeac4:	mov    QWORD PTR [rax+r14*8],r12
  4aeac8:	cmp    rcx,0x17
  4aeacc:	ja     4af0a4 
  4aead2:	sub    r13d,DWORD PTR [rsp+0x8]
  4aead7:	add    r13d,edi
  4aeada:	mov    r14,QWORD PTR [rsp+0x178]
  4aeae2:	mov    DWORD PTR [r14+rcx*8],r11d
  4aeae6:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4aeaec:	cmp    r12,0x18
  4aeaf0:	mov    r13,QWORD PTR [rsp+0x60]
  4aeaf5:	mov    r12,QWORD PTR [rsp+0x68]
  4aeafa:	jne    4aeb15 
  4aeafc:	mov    r9b,0x1
  4aeaff:	mov    ecx,0x1
  4aeb04:	mov    QWORD PTR [rsp+0x80],rcx
  4aeb0c:	mov    QWORD PTR [rsp+0x8],0x0
  4aeb15:	cmp    ebp,DWORD PTR [r15+0x218]
  4aeb1c:	jb     4aeb91 
  4aeb1e:	mov    r14,QWORD PTR [rsp+0x198]
  4aeb26:	cmp    r14,rbx
  4aeb29:	jae    4af0b9 
  4aeb2f:	mov    rcx,QWORD PTR [rsp+0x188]
  4aeb37:	mov    r13,QWORD PTR [rcx+0x8]
  4aeb3b:	mov    rcx,QWORD PTR [rax+r14*8]
  4aeb3f:	lea    r12,[rcx+0x1]
  4aeb43:	mov    QWORD PTR [rax+r14*8],r12
  4aeb47:	cmp    rcx,0x17
  4aeb4b:	ja     4af0a4 
  4aeb51:	sub    r13d,DWORD PTR [rsp+0x10]
  4aeb56:	add    r13d,edi
  4aeb59:	mov    r14,QWORD PTR [rsp+0x168]
  4aeb61:	mov    DWORD PTR [r14+rcx*8],ebp
  4aeb65:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4aeb6b:	cmp    r12,0x18
  4aeb6f:	mov    r13,QWORD PTR [rsp+0x60]
  4aeb74:	mov    r12,QWORD PTR [rsp+0x68]
  4aeb79:	jne    4aeb91 
  4aeb7b:	mov    r9b,0x1
  4aeb7e:	mov    ecx,0x1
  4aeb83:	mov    QWORD PTR [rsp+0x78],rcx
  4aeb88:	mov    QWORD PTR [rsp+0x10],0x0
  4aeb91:	cmp    r8d,DWORD PTR [r15+0x218]
  4aeb98:	jb     4ae940 
  4aeb9e:	mov    r14,QWORD PTR [rsp+0x180]
  4aeba6:	cmp    r14,rbx
  4aeba9:	jae    4af0b9 
  4aebaf:	mov    rcx,QWORD PTR [rsp+0x170]
  4aebb7:	mov    r13,QWORD PTR [rcx+0x8]
  4aebbb:	mov    rcx,QWORD PTR [rax+r14*8]
  4aebbf:	lea    r12,[rcx+0x1]
  4aebc3:	mov    QWORD PTR [rax+r14*8],r12
  4aebc7:	cmp    rcx,0x17
  4aebcb:	ja     4af0a4 
  4aebd1:	mov    rax,QWORD PTR [rsp+0x158]
  4aebd9:	add    eax,edi
  4aebdb:	add    r13d,eax
  4aebde:	mov    rax,QWORD PTR [rsp+0x160]
  4aebe6:	mov    DWORD PTR [rax+rcx*8],r8d
  4aebea:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4aebf0:	cmp    r12,0x18
  4aebf4:	mov    rax,QWORD PTR [rsp+0xa8]
  4aebfc:	mov    r13,QWORD PTR [rsp+0x60]
  4aec01:	mov    r12,QWORD PTR [rsp+0x68]
  4aec06:	jne    4ae940 
  4aec0c:	mov    r14,QWORD PTR [rsp+0x88]
  4aec14:	mov    QWORD PTR [rsp+0x18],r14
  4aec19:	mov    rdx,QWORD PTR [rsp+0x90]
  4aec21:	mov    QWORD PTR [rsp+0x20],rdx
  4aec26:	mov    rax,QWORD PTR [rsp+0x8]
  4aec2b:	mov    QWORD PTR [rsp+0x30],rax
  4aec30:	mov    r12,QWORD PTR [rsp+0x80]
  4aec38:	mov    QWORD PTR [rsp+0x28],r12
  4aec3d:	mov    rcx,QWORD PTR [rsp+0x10]
  4aec42:	mov    QWORD PTR [rsp+0x40],rcx
  4aec47:	mov    rsi,QWORD PTR [rsp+0x78]
  4aec4c:	mov    QWORD PTR [rsp+0x38],rsi
  4aec51:	mov    QWORD PTR [rsp+0x48],0x1
  4aec5a:	mov    QWORD PTR [rsp+0x50],0x0
  4aec63:	mov    eax,0x1
  4aec68:	mov    QWORD PTR [rsp+0x98],rax
  4aec70:	jmp    4aed64 
  4aec75:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aec80:	xor    edi,edi
  4aec82:	mov    rcx,QWORD PTR [rsp+0x10]
  4aec87:	mov    esi,DWORD PTR [rsp+0x74]
  4aec8b:	test   rdx,rdx
  4aec8e:	jne    4aedb2 
  4aec94:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aeca0:	test   r8,r8
  4aeca3:	jne    4aedd4 
  4aeca9:	test   rcx,rcx
  4aecac:	jne    4aedf9 
  4aecb2:	mov    rdx,QWORD PTR [rsp+0x50]
  4aecb7:	test   rdx,rdx
  4aecba:	jne    4aee28 
  4aecc0:	jmp    4ae435 
  4aecc5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aecd0:	mov    r14,QWORD PTR [rsp+0x88]
  4aecd8:	mov    QWORD PTR [rsp+0x18],r14
  4aecdd:	mov    rdx,QWORD PTR [rsp+0x90]
  4aece5:	mov    QWORD PTR [rsp+0x20],rdx
  4aecea:	mov    rax,QWORD PTR [rsp+0x8]
  4aecef:	mov    QWORD PTR [rsp+0x30],rax
  4aecf4:	mov    r12,QWORD PTR [rsp+0x80]
  4aecfc:	mov    QWORD PTR [rsp+0x28],r12
  4aed01:	mov    rcx,QWORD PTR [rsp+0x10]
  4aed06:	mov    QWORD PTR [rsp+0x40],rcx
  4aed0b:	mov    rsi,QWORD PTR [rsp+0x78]
  4aed10:	mov    QWORD PTR [rsp+0x38],rsi
  4aed15:	mov    rdi,QWORD PTR [rsp+0x140]
  4aed1d:	jmp    4aed64 
  4aed1f:	mov    r14,QWORD PTR [rsp+0x88]
  4aed27:	mov    QWORD PTR [rsp+0x18],r14
  4aed2c:	mov    rdx,QWORD PTR [rsp+0x90]
  4aed34:	mov    QWORD PTR [rsp+0x20],rdx
  4aed39:	mov    rax,QWORD PTR [rsp+0x8]
  4aed3e:	mov    QWORD PTR [rsp+0x30],rax
  4aed43:	mov    r12,QWORD PTR [rsp+0x80]
  4aed4b:	mov    QWORD PTR [rsp+0x28],r12
  4aed50:	mov    rcx,QWORD PTR [rsp+0x10]
  4aed55:	mov    QWORD PTR [rsp+0x40],rcx
  4aed5a:	mov    rsi,QWORD PTR [rsp+0x78]
  4aed5f:	mov    QWORD PTR [rsp+0x38],rsi
  4aed64:	mov    DWORD PTR [rsp+0xc8],r10d
  4aed6c:	mov    DWORD PTR [rsp+0xd8],r11d
  4aed74:	mov    DWORD PTR [rsp+0xe8],ebp
  4aed7b:	mov    DWORD PTR [rsp+0xf8],r8d
  4aed83:	mov    QWORD PTR [rsp+0x60],rsi
  4aed88:	mov    esi,DWORD PTR [rsp+0x74]
  4aed8c:	mov    r13,QWORD PTR [rsp+0x130]
  4aed94:	mov    r11,QWORD PTR [rsp+0x150]
  4aed9c:	mov    rbp,QWORD PTR [rsp+0x148]
  4aeda4:	mov    r8,QWORD PTR [rsp+0x8]
  4aeda9:	test   rdx,rdx
  4aedac:	je     4aeca0 
  4aedb2:	mov    rax,rdx
  4aedb5:	sub    rax,rdi
  4aedb8:	jb     4af06f 
  4aedbe:	add    r14,rdi
  4aedc1:	mov    QWORD PTR [rsp+0x18],r14
  4aedc6:	mov    QWORD PTR [rsp+0x20],rax
  4aedcb:	test   r8,r8
  4aedce:	je     4aeca9 
  4aedd4:	mov    rax,r8
  4aedd7:	mov    rdx,r8
  4aedda:	sub    rax,rdi
  4aeddd:	jb     4af06f 
  4aede3:	add    r12,rdi
  4aede6:	mov    QWORD PTR [rsp+0x28],r12
  4aedeb:	mov    QWORD PTR [rsp+0x30],rax
  4aedf0:	test   rcx,rcx
  4aedf3:	je     4aecb2 
  4aedf9:	mov    rax,rcx
  4aedfc:	mov    rdx,rcx
  4aedff:	sub    rax,rdi
  4aee02:	jb     4af06f 
  4aee08:	mov    rcx,QWORD PTR [rsp+0x60]
  4aee0d:	add    rcx,rdi
  4aee10:	mov    QWORD PTR [rsp+0x38],rcx
  4aee15:	mov    QWORD PTR [rsp+0x40],rax
  4aee1a:	mov    rdx,QWORD PTR [rsp+0x50]
  4aee1f:	test   rdx,rdx
  4aee22:	je     4ae435 
  4aee28:	mov    rax,rdx
  4aee2b:	sub    rax,rdi
  4aee2e:	jb     4af06f 
  4aee34:	mov    r14,QWORD PTR [rsp+0x98]
  4aee3c:	add    r14,rdi
  4aee3f:	mov    QWORD PTR [rsp+0x48],r14
  4aee44:	mov    QWORD PTR [rsp+0x50],rax
  4aee49:	jmp    4ae435 
  4aee4e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4aee56:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4aee5e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4aee66:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4aee6e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4aee76:	movups XMMWORD PTR [rsp+0x220],xmm2
  4aee7e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4aee86:	movups XMMWORD PTR [rsp+0x200],xmm0
  4aee8e:	mov    QWORD PTR [rsp+0x240],0x0
  4aee9a:	xor    r12d,r12d
  4aee9d:	jmp    4aeead 
  4aee9f:	nop
  4aeea0:	inc    r12
  4aeea3:	cmp    r12,0x4
  4aeea7:	je     4af05d 
  4aeead:	mov    rax,r12
  4aeeb0:	shl    rax,0x4
  4aeeb4:	lea    rdx,[rsp+0x200]
  4aeebc:	mov    rcx,QWORD PTR [rdx+rax*1]
  4aeec0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4aeec4:	mov    QWORD PTR [rsp+0xb8],r12
  4aeecc:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4aeed1:	cmp    r8,0x40
  4aeed5:	jb     4aef90 
  4aeedb:	mov    rsi,QWORD PTR [r15+0x2b0]
  4aeee2:	add    rsi,QWORD PTR [r15+0x270]
  4aeee9:	mov    rdi,r8
  4aeeec:	shr    rdi,0x2
  4aeef0:	cmp    rsi,rdi
  4aeef3:	ja     4aef99 
  4aeef9:	cmp    QWORD PTR [r15+0x298],0x0
  4aef01:	jne    4aef99 
  4aef07:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4aef0f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4aef17:	cmp    rdi,rbx
  4aef1a:	jae    4af0d3 
  4aef20:	shl    rdi,0x4
  4aef24:	mov    rax,QWORD PTR [rsp+0xa0]
  4aef2c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4aef30:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4aef35:	mov    rcx,rdx
  4aef38:	sub    rcx,r8
  4aef3b:	lea    rax,[rsp+0x120]
  4aef43:	mov    QWORD PTR [rsp+0x1d0],rax
  4aef4b:	lea    rax,[rsp+0xb8]
  4aef53:	mov    QWORD PTR [rsp+0x1d8],rax
  4aef5b:	lea    rax,[rsp+0x1c8]
  4aef63:	mov    QWORD PTR [rsp+0x1e0],rax
  4aef6b:	mov    QWORD PTR [rsp+0x1e8],r15
  4aef73:	mov    rdi,r15
  4aef76:	lea    r8,[rsp+0x1d0]
  4aef7e:	lea    r9,[rip+0x1e8593]        # 697518 
  4aef85:	call   60fe50 
  4aef8a:	jmp    4aeea0 
  4aef8f:	nop
  4aef90:	test   r8,r8
  4aef93:	je     4aeea0 
  4aef99:	add    rax,rsp
  4aef9c:	add    rax,0x18
  4aefa0:	mov    rsi,QWORD PTR [rax]
  4aefa3:	mov    r9d,0x1
  4aefa9:	nop    DWORD PTR [rax+0x0]
  4aefb0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4aefb6:	movzx  eax,WORD PTR [rcx+rax*2]
  4aefba:	add    rax,QWORD PTR [rcx+0x208]
  4aefc1:	mov    edx,edx
  4aefc3:	mov    edx,DWORD PTR [rax+rdx*4]
  4aefc6:	cmp    edx,DWORD PTR [r15+0x218]
  4aefcd:	jb     4af04c 
  4aefcf:	mov    rax,QWORD PTR [rsp+0xb8]
  4aefd7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4aefdf:	cmp    rdi,rbx
  4aefe2:	jae    4af094 
  4aefe8:	mov    r10,rdi
  4aefeb:	shl    r10,0x4
  4aefef:	mov    r11,QWORD PTR [rsp+0xa0]
  4aeff7:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4aeffc:	shl    rax,0x4
  4af000:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4af005:	mov    r14,QWORD PTR [rsp+0x120]
  4af00d:	mov    r11,QWORD PTR [rsp+0x128]
  4af015:	mov    rax,QWORD PTR [r14+rdi*8]
  4af019:	lea    r13,[rax+0x1]
  4af01d:	mov    QWORD PTR [r14+rdi*8],r13
  4af021:	cmp    rax,0x18
  4af025:	jae    4af07f 
  4af027:	sub    r10d,ebp
  4af02a:	add    r10d,r9d
  4af02d:	lea    rdi,[rdi+rdi*2]
  4af031:	shl    rdi,0x6
  4af035:	add    r11,rdi
  4af038:	mov    DWORD PTR [r11+rax*8],edx
  4af03c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4af042:	cmp    r13,0x18
  4af046:	je     4aeea0 
  4af04c:	cmp    r8,r9
  4af04f:	je     4aeea0 
  4af055:	inc    r9
  4af058:	jmp    4aefb0 
  4af05d:	add    rsp,0x248
  4af064:	pop    rbx
  4af065:	pop    r12
  4af067:	pop    r13
  4af069:	pop    r14
  4af06b:	pop    r15
  4af06d:	pop    rbp
  4af06e:	ret
  4af06f:	lea    rcx,[rip+0x1e83d2]        # 697448 
  4af076:	mov    rsi,rdx
  4af079:	call   QWORD PTR [rip+0x1f16e9]        # 6a0768 
  4af07f:	lea    rdx,[rip+0x1ea782]        # 699808 
  4af086:	mov    esi,0x18
  4af08b:	mov    rdi,rax
  4af08e:	call   QWORD PTR [rip+0x1f169c]        # 6a0730 
  4af094:	lea    rdx,[rip+0x1ea6dd]        # 699778 
  4af09b:	mov    rsi,rbx
  4af09e:	call   QWORD PTR [rip+0x1f168c]        # 6a0730 
  4af0a4:	lea    rdx,[rip+0x1ea75d]        # 699808 
  4af0ab:	mov    esi,0x18
  4af0b0:	mov    rdi,rcx
  4af0b3:	call   QWORD PTR [rip+0x1f1677]        # 6a0730 
  4af0b9:	mov    QWORD PTR [rsp+0x58],r14
  4af0be:	lea    rdx,[rip+0x1ea6b3]        # 699778 
  4af0c5:	mov    rdi,QWORD PTR [rsp+0x58]
  4af0ca:	mov    rsi,rbx
  4af0cd:	call   QWORD PTR [rip+0x1f165d]        # 6a0730 
  4af0d3:	lea    rdx,[rip+0x1e8386]        # 697460 
  4af0da:	mov    rsi,rbx
  4af0dd:	call   QWORD PTR [rip+0x1f164d]        # 6a0730 
  4af0e3:	lea    r8,[rip+0x1ed80e]        # 69c8f8 
  4af0ea:	mov    rsi,rcx
  4af0ed:	mov    rdx,rax
  4af0f0:	call   QWORD PTR [rip+0x1f17d2]        # 6a08c8 
  4af0f6:	lea    r8,[rip+0x1ed813]        # 69c910 
  4af0fd:	mov    rsi,rcx
  4af100:	call   QWORD PTR [rip+0x1f17c2]        # 6a08c8 
