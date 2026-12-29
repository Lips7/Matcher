
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ae480 :
  4ae480:	push   rbp
  4ae481:	push   r15
  4ae483:	push   r14
  4ae485:	push   r13
  4ae487:	push   r12
  4ae489:	push   rbx
  4ae48a:	sub    rsp,0x248
  4ae491:	mov    rbx,rcx
  4ae494:	mov    r14,rdx
  4ae497:	mov    QWORD PTR [rsp+0x80],r8
  4ae49f:	mov    QWORD PTR [rsp+0x128],r8
  4ae4a7:	mov    QWORD PTR [rsp+0x138],r9
  4ae4af:	mov    QWORD PTR [rsp+0x130],r9
  4ae4b7:	mov    QWORD PTR [rsp+0xc0],rdi
  4ae4bf:	mov    DWORD PTR [rsp+0xc8],0x0
  4ae4ca:	mov    QWORD PTR [rsp+0xd0],rdi
  4ae4d2:	mov    DWORD PTR [rsp+0xd8],0x0
  4ae4dd:	mov    QWORD PTR [rsp+0xe0],rdi
  4ae4e5:	mov    DWORD PTR [rsp+0xe8],0x0
  4ae4f0:	mov    QWORD PTR [rsp+0x68],rdi
  4ae4f5:	mov    QWORD PTR [rsp+0xf0],rdi
  4ae4fd:	mov    DWORD PTR [rsp+0xf8],0x0
  4ae508:	pxor   xmm0,xmm0
  4ae50c:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ae515:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4ae51e:	mov    QWORD PTR [rsp+0x8],0x1
  4ae527:	mov    QWORD PTR [rsp+0x10],0x0
  4ae530:	mov    QWORD PTR [rsp+0x18],0x1
  4ae539:	mov    QWORD PTR [rsp+0x20],0x0
  4ae542:	mov    QWORD PTR [rsp+0x28],0x1
  4ae54b:	mov    QWORD PTR [rsp+0x30],0x0
  4ae554:	mov    QWORD PTR [rsp+0x38],0x1
  4ae55d:	mov    QWORD PTR [rsp+0x40],0x0
  4ae566:	mov    r11,rcx
  4ae569:	shl    r11,0x4
  4ae56d:	add    r11,rdx
  4ae570:	xor    ebp,ebp
  4ae572:	mov    r9,rdx
  4ae575:	mov    QWORD PTR [rsp+0x88],r11
  4ae57d:	mov    QWORD PTR [rsp+0xb0],rdx
  4ae585:	mov    DWORD PTR [rsp+0xa4],esi
  4ae58c:	test   sil,0x1
  4ae590:	je     4ae7d0 
  4ae596:	mov    eax,0x4
  4ae59b:	xor    r12d,r12d
  4ae59e:	lea    r8,[r12*8+0x4]
  4ae5a6:	inc    r12
  4ae5a9:	neg    rax
  4ae5ac:	nop    DWORD PTR [rax+0x0]
  4ae5b0:	cmp    QWORD PTR [rsp+r8*2+0x8],0x0
  4ae5b6:	je     4ae5e0 
  4ae5b8:	add    r8,0x8
  4ae5bc:	lea    rcx,[rax+r12*1]
  4ae5c0:	inc    rcx
  4ae5c3:	inc    r12
  4ae5c6:	cmp    rcx,0x1
  4ae5ca:	jne    4ae5b0 
  4ae5cc:	jmp    4ae8b3 
  4ae5d1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae5e0:	cmp    r9,r11
  4ae5e3:	jne    4ae5ff 
  4ae5e5:	jmp    4aef8b 
  4ae5ea:	nop    WORD PTR [rax+rax*1+0x0]
  4ae5f0:	inc    rbp
  4ae5f3:	mov    r9,r15
  4ae5f6:	cmp    r15,r11
  4ae5f9:	je     4aef8b 
  4ae5ff:	lea    r15,[r9+0x10]
  4ae603:	mov    rcx,QWORD PTR [r9+0x8]
  4ae607:	lea    rdx,[rcx-0x1]
  4ae60b:	cmp    rdx,0xffe
  4ae612:	ja     4ae5f0 
  4ae614:	mov    rdi,QWORD PTR [r9]
  4ae617:	cmp    BYTE PTR [rdi],0x0
  4ae61a:	js     4ae7c5 
  4ae620:	mov    edx,ecx
  4ae622:	and    edx,0xfc0
  4ae628:	lea    r9,[rdi+rdx*1]
  4ae62c:	test   rdx,rdx
  4ae62f:	je     4ae682 
  4ae631:	xor    eax,eax
  4ae633:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae640:	lea    r10,[rdi+rax*1]
  4ae644:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ae649:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ae64f:	por    xmm1,xmm0
  4ae653:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ae659:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ae65f:	por    xmm2,xmm0
  4ae663:	por    xmm2,xmm1
  4ae667:	pmovmskb r11d,xmm2
  4ae66c:	test   r11d,r11d
  4ae66f:	jne    4ae760 
  4ae675:	add    rax,0x40
  4ae679:	add    r10,0x40
  4ae67d:	cmp    r10,r9
  4ae680:	jne    4ae640 
  4ae682:	mov    rax,rcx
  4ae685:	and    rax,0x38
  4ae689:	mov    r11,QWORD PTR [rsp+0x88]
  4ae691:	je     4ae6bd 
  4ae693:	xor    r10d,r10d
  4ae696:	cs nop WORD PTR [rax+rax*1+0x0]
  4ae6a0:	movabs r13,0x8080808080808080
  4ae6aa:	test   QWORD PTR [r9+r10*1],r13
  4ae6ae:	jne    4ae741 
  4ae6b4:	add    r10,0x8
  4ae6b8:	cmp    rax,r10
  4ae6bb:	jne    4ae6a0 
  4ae6bd:	mov    r10d,ecx
  4ae6c0:	and    r10d,0x7
  4ae6c4:	je     4ae5f0 
  4ae6ca:	cmp    BYTE PTR [r9+rax*1],0x0
  4ae6cf:	js     4ae741 
  4ae6d1:	cmp    r10d,0x1
  4ae6d5:	je     4ae5f0 
  4ae6db:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ae6e1:	js     4ae741 
  4ae6e3:	cmp    r10d,0x2
  4ae6e7:	je     4ae5f0 
  4ae6ed:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ae6f3:	js     4ae741 
  4ae6f5:	cmp    r10d,0x3
  4ae6f9:	je     4ae5f0 
  4ae6ff:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ae705:	js     4ae741 
  4ae707:	cmp    r10d,0x4
  4ae70b:	je     4ae5f0 
  4ae711:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ae717:	js     4ae741 
  4ae719:	cmp    r10d,0x5
  4ae71d:	je     4ae5f0 
  4ae723:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ae729:	js     4ae741 
  4ae72b:	cmp    r10d,0x6
  4ae72f:	je     4ae5f0 
  4ae735:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ae73b:	jns    4ae5f0 
  4ae741:	test   rdx,rdx
  4ae744:	je     4ae755 
  4ae746:	cmp    rdx,rcx
  4ae749:	je     4ae755 
  4ae74b:	cmp    BYTE PTR [r9],0xc0
  4ae74f:	jl     4af25c 
  4ae755:	and    ecx,0x3f
  4ae758:	mov    r10,r9
  4ae75b:	mov    r9,r15
  4ae75e:	jmp    4ae789 
  4ae760:	test   rax,rax
  4ae763:	mov    r11,QWORD PTR [rsp+0x88]
  4ae76b:	mov    r9,r15
  4ae76e:	je     4ae786 
  4ae770:	cmp    rcx,rax
  4ae773:	jbe    4ae780 
  4ae775:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ae779:	jge    4ae786 
  4ae77b:	jmp    4af249 
  4ae780:	jne    4af249 
  4ae786:	sub    rcx,rax
  4ae789:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ae795:	mov    QWORD PTR [rsp+r12*8+0xf8],rbp
  4ae79d:	inc    rbp
  4ae7a0:	mov    QWORD PTR [rsp+r8*2],r10
  4ae7a4:	mov    QWORD PTR [rsp+r8*2+0x8],rcx
  4ae7a9:	cmp    r12,0x5
  4ae7ad:	mov    eax,0x4
  4ae7b2:	cmovae rax,r12
  4ae7b6:	cmp    r12,0x3
  4ae7ba:	jbe    4ae59e 
  4ae7c0:	jmp    4ae8b3 
  4ae7c5:	mov    r10,rdi
  4ae7c8:	jmp    4ae75b 
  4ae7ca:	nop    WORD PTR [rax+rax*1+0x0]
  4ae7d0:	mov    r8,r9
  4ae7d3:	mov    edx,0x4
  4ae7d8:	xor    eax,eax
  4ae7da:	lea    rcx,[rax*8+0x4]
  4ae7e2:	inc    rax
  4ae7e5:	neg    rdx
  4ae7e8:	nop    DWORD PTR [rax+rax*1+0x0]
  4ae7f0:	cmp    QWORD PTR [rsp+rcx*2+0x8],0x0
  4ae7f6:	je     4ae820 
  4ae7f8:	add    rcx,0x8
  4ae7fc:	lea    rdi,[rdx+rax*1]
  4ae800:	inc    rdi
  4ae803:	inc    rax
  4ae806:	cmp    rdi,0x1
  4ae80a:	jne    4ae7f0 
  4ae80c:	jmp    4ae8b0 
  4ae811:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae820:	cmp    r8,r11
  4ae823:	je     4aef8b 
  4ae829:	mov    r9,rbp
  4ae82c:	mov    rdi,r8
  4ae82f:	nop
  4ae830:	mov    rdx,QWORD PTR [rdi+0x8]
  4ae834:	lea    r8,[rdx-0x1]
  4ae838:	cmp    r8,0xffe
  4ae83f:	jbe    4ae860 
  4ae841:	add    rdi,0x10
  4ae845:	inc    r9
  4ae848:	cmp    rdi,r11
  4ae84b:	jne    4ae830 
  4ae84d:	jmp    4aef8b 
  4ae852:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae860:	mov    r8,QWORD PTR [rdi]
  4ae863:	lea    rbp,[r9+0x1]
  4ae867:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4ae872:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4ae87a:	mov    QWORD PTR [rsp+rcx*2],r8
  4ae87e:	mov    QWORD PTR [rsp+rcx*2+0x8],rdx
  4ae883:	cmp    rax,0x5
  4ae887:	mov    edx,0x4
  4ae88c:	cmovae rdx,rax
  4ae890:	lea    r8,[rdi+0x10]
  4ae894:	cmp    rax,0x3
  4ae898:	jbe    4ae7da 
  4ae89e:	inc    r9
  4ae8a1:	add    rdi,0x10
  4ae8a5:	mov    rbp,r9
  4ae8a8:	mov    r9,rdi
  4ae8ab:	jmp    4ae8b3 
  4ae8ad:	nop    DWORD PTR [rax]
  4ae8b0:	mov    r9,r8
  4ae8b3:	mov    r12,QWORD PTR [rsp+0x8]
  4ae8b8:	mov    rdx,QWORD PTR [rsp+0x10]
  4ae8bd:	mov    r8,QWORD PTR [rsp+0x18]
  4ae8c2:	mov    r15,QWORD PTR [rsp+0x20]
  4ae8c7:	mov    rcx,QWORD PTR [rsp+0x28]
  4ae8cc:	mov    r10,QWORD PTR [rsp+0x30]
  4ae8d1:	mov    rax,QWORD PTR [rsp+0x38]
  4ae8d6:	mov    QWORD PTR [rsp+0x98],rax
  4ae8de:	cmp    rdx,r15
  4ae8e1:	mov    r13,r15
  4ae8e4:	cmovb  r13,rdx
  4ae8e8:	mov    rax,QWORD PTR [rsp+0x40]
  4ae8ed:	cmp    r13,r10
  4ae8f0:	cmovae r13,r10
  4ae8f4:	cmp    r13,rax
  4ae8f7:	cmovae r13,rax
  4ae8fb:	test   r13,r13
  4ae8fe:	je     4aee30 
  4ae904:	mov    QWORD PTR [rsp+0x60],r15
  4ae909:	mov    QWORD PTR [rsp+0x58],r10
  4ae90e:	mov    QWORD PTR [rsp+0x148],r9
  4ae916:	mov    QWORD PTR [rsp+0x150],rbp
  4ae91e:	mov    r10,QWORD PTR [rsp+0x100]
  4ae926:	mov    r11,QWORD PTR [rsp+0x108]
  4ae92e:	mov    rsi,r10
  4ae931:	shl    rsi,0x4
  4ae935:	add    rsi,r14
  4ae938:	mov    QWORD PTR [rsp+0x1a0],rsi
  4ae940:	mov    rsi,r11
  4ae943:	shl    rsi,0x4
  4ae947:	add    rsi,r14
  4ae94a:	mov    QWORD PTR [rsp+0x198],rsi
  4ae952:	mov    r15,QWORD PTR [rsp+0x110]
  4ae95a:	mov    rsi,r15
  4ae95d:	shl    rsi,0x4
  4ae961:	add    rsi,r14
  4ae964:	mov    QWORD PTR [rsp+0x180],rsi
  4ae96c:	mov    rbp,QWORD PTR [rsp+0x118]
  4ae974:	mov    rsi,rbp
  4ae977:	shl    rsi,0x4
  4ae97b:	add    rsi,r14
  4ae97e:	mov    QWORD PTR [rsp+0x170],rsi
  4ae986:	mov    rdi,QWORD PTR [rsp+0x68]
  4ae98b:	mov    rsi,QWORD PTR [rdi+0x210]
  4ae992:	mov    r9,rcx
  4ae995:	mov    ecx,DWORD PTR [rdi+0x218]
  4ae99b:	sub    rsi,rcx
  4ae99e:	shl    rsi,0x2
  4ae9a2:	add    rsi,QWORD PTR [rdi+0x208]
  4ae9a9:	mov    QWORD PTR [rsp+0x48],r10
  4ae9ae:	lea    rdi,[r10+r10*2]
  4ae9b2:	shl    rdi,0x6
  4ae9b6:	mov    rcx,QWORD PTR [rsp+0x138]
  4ae9be:	add    rdi,rcx
  4ae9c1:	mov    QWORD PTR [rsp+0x190],rdi
  4ae9c9:	mov    QWORD PTR [rsp+0x90],r11
  4ae9d1:	lea    rdi,[r11+r11*2]
  4ae9d5:	shl    rdi,0x6
  4ae9d9:	add    rdi,rcx
  4ae9dc:	mov    QWORD PTR [rsp+0x178],rdi
  4ae9e4:	lea    rdi,[r15+r15*2]
  4ae9e8:	shl    rdi,0x6
  4ae9ec:	add    rdi,rcx
  4ae9ef:	mov    QWORD PTR [rsp+0x168],rdi
  4ae9f7:	mov    QWORD PTR [rsp+0x188],rbp
  4ae9ff:	lea    rdi,[rbp*2+0x0]
  4aea07:	add    rdi,rbp
  4aea0a:	shl    rdi,0x6
  4aea0e:	add    rdi,rcx
  4aea11:	mov    QWORD PTR [rsp+0x160],rdi
  4aea19:	mov    QWORD PTR [rsp+0x140],r13
  4aea21:	neg    r13
  4aea24:	mov    QWORD PTR [rsp+0x1a8],r13
  4aea2c:	neg    eax
  4aea2e:	movzx  eax,ax
  4aea31:	mov    QWORD PTR [rsp+0x158],rax
  4aea39:	mov    rcx,rdx
  4aea3c:	mov    r10,r8
  4aea3f:	mov    r8d,DWORD PTR [rsp+0xc8]
  4aea47:	mov    r13,r12
  4aea4a:	mov    r12d,DWORD PTR [rsp+0xd8]
  4aea52:	mov    r11d,DWORD PTR [rsp+0xe8]
  4aea5a:	mov    eax,DWORD PTR [rsp+0xf8]
  4aea61:	mov    edi,0x1
  4aea66:	mov    QWORD PTR [rsp+0x1c0],r9
  4aea6e:	mov    QWORD PTR [rsp+0x70],r9
  4aea73:	mov    QWORD PTR [rsp+0x1b8],r10
  4aea7b:	mov    QWORD PTR [rsp+0x78],r10
  4aea80:	mov    QWORD PTR [rsp+0x1b0],r13
  4aea88:	mov    rdx,r13
  4aea8b:	mov    QWORD PTR [rsp+0x50],rcx
  4aea90:	mov    QWORD PTR [rsp+0xa8],rcx
  4aea98:	jmp    4aeac4 
  4aea9a:	nop    WORD PTR [rax+rax*1+0x0]
  4aeaa0:	test   bpl,bpl
  4aeaa3:	jne    4aee65 
  4aeaa9:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4aeab1:	add    rcx,rdi
  4aeab4:	inc    rcx
  4aeab7:	inc    rdi
  4aeaba:	cmp    rcx,0x1
  4aeabe:	je     4aede0 
  4aeac4:	mov    rcx,QWORD PTR [rsp+0x1b0]
  4aeacc:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4aead1:	mov    r9,QWORD PTR [rsp+0x1b8]
  4aead9:	movzx  r9d,BYTE PTR [r9+rdi*1-0x1]
  4aeadf:	mov    r10,QWORD PTR [rsp+0x1c0]
  4aeae7:	movzx  r13d,BYTE PTR [r10+rdi*1-0x1]
  4aeaed:	mov    r10,QWORD PTR [rsp+0x98]
  4aeaf5:	movzx  ebp,BYTE PTR [r10+rdi*1-0x1]
  4aeafb:	mov    r10,QWORD PTR [rsp+0x68]
  4aeb00:	movzx  ecx,WORD PTR [r10+rcx*2]
  4aeb05:	movsxd r8,r8d
  4aeb08:	add    rcx,rsi
  4aeb0b:	mov    r8d,DWORD PTR [rcx+r8*4]
  4aeb0f:	movzx  ecx,WORD PTR [r10+r9*2]
  4aeb14:	movsxd r9,r12d
  4aeb17:	add    rcx,rsi
  4aeb1a:	mov    r12d,DWORD PTR [rcx+r9*4]
  4aeb1e:	movzx  ecx,WORD PTR [r10+r13*2]
  4aeb23:	movsxd r9,r11d
  4aeb26:	add    rcx,rsi
  4aeb29:	mov    r11d,DWORD PTR [rcx+r9*4]
  4aeb2d:	movzx  ecx,WORD PTR [r10+rbp*2]
  4aeb32:	cdqe
  4aeb34:	add    rcx,rsi
  4aeb37:	mov    eax,DWORD PTR [rcx+rax*4]
  4aeb3a:	mov    ecx,r12d
  4aeb3d:	or     ecx,r8d
  4aeb40:	or     ecx,r11d
  4aeb43:	or     ecx,eax
  4aeb45:	jns    4aeaa9 
  4aeb4b:	test   r8d,r8d
  4aeb4e:	mov    rcx,QWORD PTR [rsp+0x90]
  4aeb56:	js     4aeb68 
  4aeb58:	xor    ebp,ebp
  4aeb5a:	test   r12d,r12d
  4aeb5d:	jns    4aec90 
  4aeb63:	jmp    4aec06 
  4aeb68:	mov    rbp,QWORD PTR [rsp+0x48]
  4aeb6d:	cmp    rbp,rbx
  4aeb70:	jae    4af224 
  4aeb76:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4aeb7e:	mov    r9,QWORD PTR [rcx+0x8]
  4aeb82:	mov    r10,QWORD PTR [rsp+0x80]
  4aeb8a:	mov    rcx,QWORD PTR [r10+rbp*8]
  4aeb8e:	lea    r13,[rcx+0x1]
  4aeb92:	mov    QWORD PTR [r10+rbp*8],r13
  4aeb96:	cmp    rcx,0x18
  4aeb9a:	jae    4af1f0 
  4aeba0:	sub    r9d,DWORD PTR [rsp+0xa8]
  4aeba8:	add    r9d,edi
  4aebab:	mov    r10,QWORD PTR [rsp+0x190]
  4aebb3:	mov    DWORD PTR [r10+rcx*8],r8d
  4aebb7:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4aebbd:	cmp    r13,0x18
  4aebc1:	jne    4aebf3 
  4aebc3:	mov    bpl,0x1
  4aebc6:	mov    edx,0x1
  4aebcb:	mov    QWORD PTR [rsp+0x50],0x0
  4aebd4:	mov    QWORD PTR [rsp+0xa8],0x0
  4aebe0:	mov    rcx,QWORD PTR [rsp+0x90]
  4aebe8:	test   r12d,r12d
  4aebeb:	jns    4aec90 
  4aebf1:	jmp    4aec06 
  4aebf3:	xor    ebp,ebp
  4aebf5:	mov    rcx,QWORD PTR [rsp+0x90]
  4aebfd:	test   r12d,r12d
  4aec00:	jns    4aec90 
  4aec06:	cmp    rcx,rbx
  4aec09:	jae    4af205 
  4aec0f:	mov    r14d,ebp
  4aec12:	mov    rbp,r15
  4aec15:	mov    r15,rdx
  4aec18:	mov    rdx,QWORD PTR [rsp+0x198]
  4aec20:	mov    r9,QWORD PTR [rdx+0x8]
  4aec24:	mov    r10,QWORD PTR [rsp+0x80]
  4aec2c:	mov    rdx,rcx
  4aec2f:	mov    rcx,QWORD PTR [r10+rcx*8]
  4aec33:	lea    r13,[rcx+0x1]
  4aec37:	mov    QWORD PTR [r10+rdx*8],r13
  4aec3b:	cmp    rcx,0x17
  4aec3f:	ja     4af1f0 
  4aec45:	sub    r9d,DWORD PTR [rsp+0x60]
  4aec4a:	add    r9d,edi
  4aec4d:	mov    rdx,QWORD PTR [rsp+0x178]
  4aec55:	mov    DWORD PTR [rdx+rcx*8],r12d
  4aec59:	mov    WORD PTR [rdx+rcx*8+0x4],r9w
  4aec5f:	cmp    r13,0x18
  4aec63:	mov    rdx,r15
  4aec66:	mov    r15,rbp
  4aec69:	mov    ebp,r14d
  4aec6c:	mov    r14,QWORD PTR [rsp+0xb0]
  4aec74:	jne    4aec90 
  4aec76:	mov    bpl,0x1
  4aec79:	mov    ecx,0x1
  4aec7e:	mov    QWORD PTR [rsp+0x78],rcx
  4aec83:	mov    QWORD PTR [rsp+0x60],0x0
  4aec8c:	nop    DWORD PTR [rax+0x0]
  4aec90:	test   r11d,r11d
  4aec93:	jns    4aed00 
  4aec95:	cmp    r15,rbx
  4aec98:	jae    4af21f 
  4aec9e:	mov    rcx,QWORD PTR [rsp+0x180]
  4aeca6:	mov    r9,QWORD PTR [rcx+0x8]
  4aecaa:	mov    r10,QWORD PTR [rsp+0x80]
  4aecb2:	mov    rcx,QWORD PTR [r10+r15*8]
  4aecb6:	lea    r13,[rcx+0x1]
  4aecba:	mov    QWORD PTR [r10+r15*8],r13
  4aecbe:	cmp    rcx,0x17
  4aecc2:	ja     4af1f0 
  4aecc8:	sub    r9d,DWORD PTR [rsp+0x58]
  4aeccd:	add    r9d,edi
  4aecd0:	mov    r10,QWORD PTR [rsp+0x168]
  4aecd8:	mov    DWORD PTR [r10+rcx*8],r11d
  4aecdc:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4aece2:	cmp    r13,0x18
  4aece6:	jne    4aed00 
  4aece8:	mov    bpl,0x1
  4aeceb:	mov    ecx,0x1
  4aecf0:	mov    QWORD PTR [rsp+0x70],rcx
  4aecf5:	mov    QWORD PTR [rsp+0x58],0x0
  4aecfe:	xchg   ax,ax
  4aed00:	test   eax,eax
  4aed02:	jns    4aeaa0 
  4aed08:	mov    rcx,QWORD PTR [rsp+0x188]
  4aed10:	cmp    rcx,rbx
  4aed13:	jae    4af205 
  4aed19:	mov    r14d,ebp
  4aed1c:	mov    r9,QWORD PTR [rsp+0x170]
  4aed24:	mov    r9,QWORD PTR [r9+0x8]
  4aed28:	mov    r10,QWORD PTR [rsp+0x80]
  4aed30:	mov    rbp,rcx
  4aed33:	mov    rcx,QWORD PTR [r10+rcx*8]
  4aed37:	lea    r13,[rcx+0x1]
  4aed3b:	mov    QWORD PTR [r10+rbp*8],r13
  4aed3f:	cmp    rcx,0x17
  4aed43:	ja     4af1f0 
  4aed49:	mov    r10,QWORD PTR [rsp+0x158]
  4aed51:	add    r10d,edi
  4aed54:	add    r9d,r10d
  4aed57:	mov    r10,QWORD PTR [rsp+0x160]
  4aed5f:	mov    DWORD PTR [r10+rcx*8],eax
  4aed63:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4aed69:	cmp    r13,0x18
  4aed6d:	mov    ebp,r14d
  4aed70:	mov    r14,QWORD PTR [rsp+0xb0]
  4aed78:	jne    4aeaa0 
  4aed7e:	mov    QWORD PTR [rsp+0x8],rdx
  4aed83:	mov    rcx,QWORD PTR [rsp+0x50]
  4aed88:	mov    QWORD PTR [rsp+0x10],rcx
  4aed8d:	mov    r15,QWORD PTR [rsp+0x60]
  4aed92:	mov    QWORD PTR [rsp+0x20],r15
  4aed97:	mov    rsi,QWORD PTR [rsp+0x78]
  4aed9c:	mov    QWORD PTR [rsp+0x18],rsi
  4aeda1:	mov    r10,QWORD PTR [rsp+0x58]
  4aeda6:	mov    QWORD PTR [rsp+0x30],r10
  4aedab:	mov    r9,rdx
  4aedae:	mov    rdx,QWORD PTR [rsp+0x70]
  4aedb3:	mov    QWORD PTR [rsp+0x28],rdx
  4aedb8:	mov    QWORD PTR [rsp+0x38],0x1
  4aedc1:	mov    QWORD PTR [rsp+0x40],0x0
  4aedca:	mov    ecx,0x1
  4aedcf:	mov    QWORD PTR [rsp+0x98],rcx
  4aedd7:	jmp    4aee9f 
  4aeddc:	nop    DWORD PTR [rax+0x0]
  4aede0:	mov    QWORD PTR [rsp+0x8],rdx
  4aede5:	mov    rcx,QWORD PTR [rsp+0x50]
  4aedea:	mov    QWORD PTR [rsp+0x10],rcx
  4aedef:	mov    r15,QWORD PTR [rsp+0x60]
  4aedf4:	mov    QWORD PTR [rsp+0x20],r15
  4aedf9:	mov    rsi,QWORD PTR [rsp+0x78]
  4aedfe:	mov    QWORD PTR [rsp+0x18],rsi
  4aee03:	mov    r10,QWORD PTR [rsp+0x58]
  4aee08:	mov    QWORD PTR [rsp+0x30],r10
  4aee0d:	mov    r9,rdx
  4aee10:	mov    rdx,QWORD PTR [rsp+0x70]
  4aee15:	mov    QWORD PTR [rsp+0x28],rdx
  4aee1a:	mov    rdi,QWORD PTR [rsp+0x140]
  4aee22:	jmp    4aee9f 
  4aee24:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aee30:	xor    edi,edi
  4aee32:	test   rdx,rdx
  4aee35:	jne    4aeef4 
  4aee3b:	nop    DWORD PTR [rax+rax*1+0x0]
  4aee40:	test   r15,r15
  4aee43:	jne    4aef16 
  4aee49:	test   r10,r10
  4aee4c:	jne    4aef3b 
  4aee52:	mov    rdx,QWORD PTR [rsp+0x40]
  4aee57:	test   rdx,rdx
  4aee5a:	jne    4aef65 
  4aee60:	jmp    4ae58c 
  4aee65:	mov    QWORD PTR [rsp+0x8],rdx
  4aee6a:	mov    rcx,QWORD PTR [rsp+0x50]
  4aee6f:	mov    QWORD PTR [rsp+0x10],rcx
  4aee74:	mov    r15,QWORD PTR [rsp+0x60]
  4aee79:	mov    QWORD PTR [rsp+0x20],r15
  4aee7e:	mov    rsi,QWORD PTR [rsp+0x78]
  4aee83:	mov    QWORD PTR [rsp+0x18],rsi
  4aee88:	mov    r10,QWORD PTR [rsp+0x58]
  4aee8d:	mov    QWORD PTR [rsp+0x30],r10
  4aee92:	mov    r9,rdx
  4aee95:	mov    rdx,QWORD PTR [rsp+0x70]
  4aee9a:	mov    QWORD PTR [rsp+0x28],rdx
  4aee9f:	mov    DWORD PTR [rsp+0xc8],r8d
  4aeea7:	mov    DWORD PTR [rsp+0xd8],r12d
  4aeeaf:	mov    DWORD PTR [rsp+0xe8],r11d
  4aeeb7:	mov    DWORD PTR [rsp+0xf8],eax
  4aeebe:	mov    rcx,rdx
  4aeec1:	mov    r8,rsi
  4aeec4:	mov    r12,r9
  4aeec7:	mov    esi,DWORD PTR [rsp+0xa4]
  4aeece:	mov    r11,QWORD PTR [rsp+0x88]
  4aeed6:	mov    rbp,QWORD PTR [rsp+0x150]
  4aeede:	mov    r9,QWORD PTR [rsp+0x148]
  4aeee6:	mov    rdx,QWORD PTR [rsp+0x50]
  4aeeeb:	test   rdx,rdx
  4aeeee:	je     4aee40 
  4aeef4:	mov    rax,rdx
  4aeef7:	sub    rax,rdi
  4aeefa:	jb     4af1bb 
  4aef00:	add    r12,rdi
  4aef03:	mov    QWORD PTR [rsp+0x8],r12
  4aef08:	mov    QWORD PTR [rsp+0x10],rax
  4aef0d:	test   r15,r15
  4aef10:	je     4aee49 
  4aef16:	mov    rax,r15
  4aef19:	mov    rdx,r15
  4aef1c:	sub    rax,rdi
  4aef1f:	jb     4af1bb 
  4aef25:	add    r8,rdi
  4aef28:	mov    QWORD PTR [rsp+0x18],r8
  4aef2d:	mov    QWORD PTR [rsp+0x20],rax
  4aef32:	test   r10,r10
  4aef35:	je     4aee52 
  4aef3b:	mov    rax,r10
  4aef3e:	mov    rdx,r10
  4aef41:	sub    rax,rdi
  4aef44:	jb     4af1bb 
  4aef4a:	add    rcx,rdi
  4aef4d:	mov    QWORD PTR [rsp+0x28],rcx
  4aef52:	mov    QWORD PTR [rsp+0x30],rax
  4aef57:	mov    rdx,QWORD PTR [rsp+0x40]
  4aef5c:	test   rdx,rdx
  4aef5f:	je     4ae58c 
  4aef65:	mov    rax,rdx
  4aef68:	sub    rax,rdi
  4aef6b:	jb     4af1bb 
  4aef71:	mov    rcx,QWORD PTR [rsp+0x98]
  4aef79:	add    rcx,rdi
  4aef7c:	mov    QWORD PTR [rsp+0x38],rcx
  4aef81:	mov    QWORD PTR [rsp+0x40],rax
  4aef86:	jmp    4ae58c 
  4aef8b:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4aef93:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4aef9b:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4aefa3:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4aefab:	movups XMMWORD PTR [rsp+0x230],xmm3
  4aefb3:	movups XMMWORD PTR [rsp+0x220],xmm2
  4aefbb:	movups XMMWORD PTR [rsp+0x210],xmm1
  4aefc3:	movups XMMWORD PTR [rsp+0x200],xmm0
  4aefcb:	mov    QWORD PTR [rsp+0x240],0x0
  4aefd7:	xor    r12d,r12d
  4aefda:	jmp    4af06d 
  4aefdf:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4aefe7:	mov    QWORD PTR [rsp+0x1c8],rdi
  4aefef:	cmp    rdi,rbx
  4aeff2:	jae    4af239 
  4aeff8:	shl    rdi,0x4
  4aeffc:	mov    rsi,QWORD PTR [r14+rdi*1]
  4af000:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4af005:	mov    rcx,rdx
  4af008:	sub    rcx,r8
  4af00b:	lea    rax,[rsp+0x128]
  4af013:	mov    QWORD PTR [rsp+0x1d0],rax
  4af01b:	lea    rax,[rsp+0xb8]
  4af023:	mov    QWORD PTR [rsp+0x1d8],rax
  4af02b:	lea    rax,[rsp+0x1c8]
  4af033:	mov    QWORD PTR [rsp+0x1e0],rax
  4af03b:	mov    rdi,QWORD PTR [rsp+0x68]
  4af040:	mov    QWORD PTR [rsp+0x1e8],rdi
  4af048:	lea    r8,[rsp+0x1d0]
  4af050:	lea    r9,[rip+0x1e7969]        # 6969c0 
  4af057:	call   60f1f0 
  4af05c:	nop    DWORD PTR [rax+0x0]
  4af060:	inc    r12
  4af063:	cmp    r12,0x4
  4af067:	je     4af1a9 
  4af06d:	mov    rax,r12
  4af070:	shl    rax,0x4
  4af074:	lea    rdx,[rsp+0x200]
  4af07c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4af080:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4af084:	mov    QWORD PTR [rsp+0xb8],r12
  4af08c:	mov    r8,QWORD PTR [rsp+rax*1+0x10]
  4af091:	cmp    r8,0x40
  4af095:	jb     4af0d0 
  4af097:	mov    rdi,QWORD PTR [rsp+0x68]
  4af09c:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4af0a3:	add    rsi,QWORD PTR [rdi+0x270]
  4af0aa:	mov    rdi,r8
  4af0ad:	shr    rdi,0x2
  4af0b1:	cmp    rsi,rdi
  4af0b4:	ja     4af0d5 
  4af0b6:	mov    rsi,QWORD PTR [rsp+0x68]
  4af0bb:	cmp    QWORD PTR [rsi+0x298],0x0
  4af0c3:	jne    4af0d5 
  4af0c5:	jmp    4aefdf 
  4af0ca:	nop    WORD PTR [rax+rax*1+0x0]
  4af0d0:	test   r8,r8
  4af0d3:	je     4af060 
  4af0d5:	add    rax,rsp
  4af0d8:	add    rax,0x8
  4af0dc:	mov    rsi,QWORD PTR [rax]
  4af0df:	mov    r9d,0x1
  4af0e5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af0f0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4af0f6:	movzx  eax,WORD PTR [rcx+rax*2]
  4af0fa:	mov    rdi,QWORD PTR [rcx+0x210]
  4af101:	mov    r10d,DWORD PTR [rcx+0x218]
  4af108:	sub    rdi,r10
  4af10b:	shl    rdi,0x2
  4af10f:	add    rdi,QWORD PTR [rcx+0x208]
  4af116:	movsxd rdx,edx
  4af119:	add    rdi,rax
  4af11c:	mov    edx,DWORD PTR [rdi+rdx*4]
  4af11f:	test   edx,edx
  4af121:	jns    4af198 
  4af123:	mov    rax,QWORD PTR [rsp+0xb8]
  4af12b:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4af133:	cmp    rdi,rbx
  4af136:	jae    4af1e0 
  4af13c:	mov    r10,rdi
  4af13f:	shl    r10,0x4
  4af143:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4af148:	shl    rax,0x4
  4af14c:	mov    rbp,QWORD PTR [rsp+rax*1+0x10]
  4af151:	mov    r15,QWORD PTR [rsp+0x128]
  4af159:	mov    r11,QWORD PTR [rsp+0x130]
  4af161:	mov    rax,QWORD PTR [r15+rdi*8]
  4af165:	lea    r13,[rax+0x1]
  4af169:	mov    QWORD PTR [r15+rdi*8],r13
  4af16d:	cmp    rax,0x18
  4af171:	jae    4af1cb 
  4af173:	sub    r10d,ebp
  4af176:	add    r10d,r9d
  4af179:	lea    rdi,[rdi+rdi*2]
  4af17d:	shl    rdi,0x6
  4af181:	add    r11,rdi
  4af184:	mov    DWORD PTR [r11+rax*8],edx
  4af188:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4af18e:	cmp    r13,0x18
  4af192:	je     4af060 
  4af198:	cmp    r8,r9
  4af19b:	je     4af060 
  4af1a1:	inc    r9
  4af1a4:	jmp    4af0f0 
  4af1a9:	add    rsp,0x248
  4af1b0:	pop    rbx
  4af1b1:	pop    r12
  4af1b3:	pop    r13
  4af1b5:	pop    r14
  4af1b7:	pop    r15
  4af1b9:	pop    rbp
  4af1ba:	ret
  4af1bb:	lea    rcx,[rip+0x1e772e]        # 6968f0 
  4af1c2:	mov    rsi,rdx
  4af1c5:	call   QWORD PTR [rip+0x1f0a75]        # 69fc40 
  4af1cb:	lea    rdx,[rip+0x1e9aae]        # 698c80 
  4af1d2:	mov    esi,0x18
  4af1d7:	mov    rdi,rax
  4af1da:	call   QWORD PTR [rip+0x1f0a28]        # 69fc08 
  4af1e0:	lea    rdx,[rip+0x1e9a21]        # 698c08 
  4af1e7:	mov    rsi,rbx
  4af1ea:	call   QWORD PTR [rip+0x1f0a18]        # 69fc08 
  4af1f0:	lea    rdx,[rip+0x1e9a89]        # 698c80 
  4af1f7:	mov    esi,0x18
  4af1fc:	mov    rdi,rcx
  4af1ff:	call   QWORD PTR [rip+0x1f0a03]        # 69fc08 
  4af205:	mov    QWORD PTR [rsp+0x48],rcx
  4af20a:	lea    rdx,[rip+0x1e99f7]        # 698c08 
  4af211:	mov    rdi,QWORD PTR [rsp+0x48]
  4af216:	mov    rsi,rbx
  4af219:	call   QWORD PTR [rip+0x1f09e9]        # 69fc08 
  4af21f:	mov    QWORD PTR [rsp+0x48],r15
  4af224:	lea    rdx,[rip+0x1e99dd]        # 698c08 
  4af22b:	mov    rdi,QWORD PTR [rsp+0x48]
  4af230:	mov    rsi,rbx
  4af233:	call   QWORD PTR [rip+0x1f09cf]        # 69fc08 
  4af239:	lea    rdx,[rip+0x1e76c8]        # 696908 
  4af240:	mov    rsi,rbx
  4af243:	call   QWORD PTR [rip+0x1f09bf]        # 69fc08 
  4af249:	lea    r8,[rip+0x1ecb80]        # 69bdd0 
  4af250:	mov    rsi,rcx
  4af253:	mov    rdx,rax
  4af256:	call   QWORD PTR [rip+0x1f0b44]        # 69fda0 
  4af25c:	lea    r8,[rip+0x1ecb85]        # 69bde8 
  4af263:	mov    rsi,rcx
  4af266:	call   QWORD PTR [rip+0x1f0b34]        # 69fda0 
