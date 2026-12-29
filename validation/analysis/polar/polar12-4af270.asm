
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

00000000004af270 :
  4af270:	push   rbp
  4af271:	push   r15
  4af273:	push   r14
  4af275:	push   r13
  4af277:	push   r12
  4af279:	push   rbx
  4af27a:	sub    rsp,0x248
  4af281:	mov    rbx,rcx
  4af284:	mov    r14,rdx
  4af287:	mov    QWORD PTR [rsp+0x80],r8
  4af28f:	mov    QWORD PTR [rsp+0x128],r8
  4af297:	mov    QWORD PTR [rsp+0x138],r9
  4af29f:	mov    QWORD PTR [rsp+0x130],r9
  4af2a7:	mov    QWORD PTR [rsp+0xc0],rdi
  4af2af:	mov    DWORD PTR [rsp+0xc8],0x0
  4af2ba:	mov    QWORD PTR [rsp+0xd0],rdi
  4af2c2:	mov    DWORD PTR [rsp+0xd8],0x0
  4af2cd:	mov    QWORD PTR [rsp+0xe0],rdi
  4af2d5:	mov    DWORD PTR [rsp+0xe8],0x0
  4af2e0:	mov    QWORD PTR [rsp+0x68],rdi
  4af2e5:	mov    QWORD PTR [rsp+0xf0],rdi
  4af2ed:	mov    DWORD PTR [rsp+0xf8],0x0
  4af2f8:	pxor   xmm0,xmm0
  4af2fc:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4af305:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4af30e:	mov    QWORD PTR [rsp+0x8],0x1
  4af317:	mov    QWORD PTR [rsp+0x10],0x0
  4af320:	mov    QWORD PTR [rsp+0x18],0x1
  4af329:	mov    QWORD PTR [rsp+0x20],0x0
  4af332:	mov    QWORD PTR [rsp+0x28],0x1
  4af33b:	mov    QWORD PTR [rsp+0x30],0x0
  4af344:	mov    QWORD PTR [rsp+0x38],0x1
  4af34d:	mov    QWORD PTR [rsp+0x40],0x0
  4af356:	mov    r11,rcx
  4af359:	shl    r11,0x4
  4af35d:	add    r11,rdx
  4af360:	xor    ebp,ebp
  4af362:	mov    r9,rdx
  4af365:	mov    QWORD PTR [rsp+0x88],r11
  4af36d:	mov    QWORD PTR [rsp+0xb0],rdx
  4af375:	mov    DWORD PTR [rsp+0xa4],esi
  4af37c:	test   sil,0x1
  4af380:	je     4af5c0 
  4af386:	mov    eax,0x4
  4af38b:	xor    r12d,r12d
  4af38e:	lea    r8,[r12*8+0x4]
  4af396:	inc    r12
  4af399:	neg    rax
  4af39c:	nop    DWORD PTR [rax+0x0]
  4af3a0:	cmp    QWORD PTR [rsp+r8*2+0x8],0x0
  4af3a6:	je     4af3d0 
  4af3a8:	add    r8,0x8
  4af3ac:	lea    rcx,[rax+r12*1]
  4af3b0:	inc    rcx
  4af3b3:	inc    r12
  4af3b6:	cmp    rcx,0x1
  4af3ba:	jne    4af3a0 
  4af3bc:	jmp    4af6a3 
  4af3c1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af3d0:	cmp    r9,r11
  4af3d3:	jne    4af3ef 
  4af3d5:	jmp    4afd7b 
  4af3da:	nop    WORD PTR [rax+rax*1+0x0]
  4af3e0:	inc    rbp
  4af3e3:	mov    r9,r15
  4af3e6:	cmp    r15,r11
  4af3e9:	je     4afd7b 
  4af3ef:	lea    r15,[r9+0x10]
  4af3f3:	mov    rcx,QWORD PTR [r9+0x8]
  4af3f7:	lea    rdx,[rcx-0x1]
  4af3fb:	cmp    rdx,0xffe
  4af402:	ja     4af3e0 
  4af404:	mov    rdi,QWORD PTR [r9]
  4af407:	cmp    BYTE PTR [rdi],0x0
  4af40a:	js     4af5b5 
  4af410:	mov    edx,ecx
  4af412:	and    edx,0xfc0
  4af418:	lea    r9,[rdi+rdx*1]
  4af41c:	test   rdx,rdx
  4af41f:	je     4af472 
  4af421:	xor    eax,eax
  4af423:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af430:	lea    r10,[rdi+rax*1]
  4af434:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4af439:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4af43f:	por    xmm1,xmm0
  4af443:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4af449:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4af44f:	por    xmm2,xmm0
  4af453:	por    xmm2,xmm1
  4af457:	pmovmskb r11d,xmm2
  4af45c:	test   r11d,r11d
  4af45f:	jne    4af550 
  4af465:	add    rax,0x40
  4af469:	add    r10,0x40
  4af46d:	cmp    r10,r9
  4af470:	jne    4af430 
  4af472:	mov    rax,rcx
  4af475:	and    rax,0x38
  4af479:	mov    r11,QWORD PTR [rsp+0x88]
  4af481:	je     4af4ad 
  4af483:	xor    r10d,r10d
  4af486:	cs nop WORD PTR [rax+rax*1+0x0]
  4af490:	movabs r13,0x8080808080808080
  4af49a:	test   QWORD PTR [r9+r10*1],r13
  4af49e:	jne    4af531 
  4af4a4:	add    r10,0x8
  4af4a8:	cmp    rax,r10
  4af4ab:	jne    4af490 
  4af4ad:	mov    r10d,ecx
  4af4b0:	and    r10d,0x7
  4af4b4:	je     4af3e0 
  4af4ba:	cmp    BYTE PTR [r9+rax*1],0x0
  4af4bf:	js     4af531 
  4af4c1:	cmp    r10d,0x1
  4af4c5:	je     4af3e0 
  4af4cb:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4af4d1:	js     4af531 
  4af4d3:	cmp    r10d,0x2
  4af4d7:	je     4af3e0 
  4af4dd:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4af4e3:	js     4af531 
  4af4e5:	cmp    r10d,0x3
  4af4e9:	je     4af3e0 
  4af4ef:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4af4f5:	js     4af531 
  4af4f7:	cmp    r10d,0x4
  4af4fb:	je     4af3e0 
  4af501:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4af507:	js     4af531 
  4af509:	cmp    r10d,0x5
  4af50d:	je     4af3e0 
  4af513:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4af519:	js     4af531 
  4af51b:	cmp    r10d,0x6
  4af51f:	je     4af3e0 
  4af525:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4af52b:	jns    4af3e0 
  4af531:	test   rdx,rdx
  4af534:	je     4af545 
  4af536:	cmp    rdx,rcx
  4af539:	je     4af545 
  4af53b:	cmp    BYTE PTR [r9],0xc0
  4af53f:	jl     4b004c 
  4af545:	and    ecx,0x3f
  4af548:	mov    r10,r9
  4af54b:	mov    r9,r15
  4af54e:	jmp    4af579 
  4af550:	test   rax,rax
  4af553:	mov    r11,QWORD PTR [rsp+0x88]
  4af55b:	mov    r9,r15
  4af55e:	je     4af576 
  4af560:	cmp    rcx,rax
  4af563:	jbe    4af570 
  4af565:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4af569:	jge    4af576 
  4af56b:	jmp    4b0039 
  4af570:	jne    4b0039 
  4af576:	sub    rcx,rax
  4af579:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4af585:	mov    QWORD PTR [rsp+r12*8+0xf8],rbp
  4af58d:	inc    rbp
  4af590:	mov    QWORD PTR [rsp+r8*2],r10
  4af594:	mov    QWORD PTR [rsp+r8*2+0x8],rcx
  4af599:	cmp    r12,0x5
  4af59d:	mov    eax,0x4
  4af5a2:	cmovae rax,r12
  4af5a6:	cmp    r12,0x3
  4af5aa:	jbe    4af38e 
  4af5b0:	jmp    4af6a3 
  4af5b5:	mov    r10,rdi
  4af5b8:	jmp    4af54b 
  4af5ba:	nop    WORD PTR [rax+rax*1+0x0]
  4af5c0:	mov    r8,r9
  4af5c3:	mov    edx,0x4
  4af5c8:	xor    eax,eax
  4af5ca:	lea    rcx,[rax*8+0x4]
  4af5d2:	inc    rax
  4af5d5:	neg    rdx
  4af5d8:	nop    DWORD PTR [rax+rax*1+0x0]
  4af5e0:	cmp    QWORD PTR [rsp+rcx*2+0x8],0x0
  4af5e6:	je     4af610 
  4af5e8:	add    rcx,0x8
  4af5ec:	lea    rdi,[rdx+rax*1]
  4af5f0:	inc    rdi
  4af5f3:	inc    rax
  4af5f6:	cmp    rdi,0x1
  4af5fa:	jne    4af5e0 
  4af5fc:	jmp    4af6a0 
  4af601:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af610:	cmp    r8,r11
  4af613:	je     4afd7b 
  4af619:	mov    r9,rbp
  4af61c:	mov    rdi,r8
  4af61f:	nop
  4af620:	mov    rdx,QWORD PTR [rdi+0x8]
  4af624:	lea    r8,[rdx-0x1]
  4af628:	cmp    r8,0xffe
  4af62f:	jbe    4af650 
  4af631:	add    rdi,0x10
  4af635:	inc    r9
  4af638:	cmp    rdi,r11
  4af63b:	jne    4af620 
  4af63d:	jmp    4afd7b 
  4af642:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af650:	mov    r8,QWORD PTR [rdi]
  4af653:	lea    rbp,[r9+0x1]
  4af657:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4af662:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4af66a:	mov    QWORD PTR [rsp+rcx*2],r8
  4af66e:	mov    QWORD PTR [rsp+rcx*2+0x8],rdx
  4af673:	cmp    rax,0x5
  4af677:	mov    edx,0x4
  4af67c:	cmovae rdx,rax
  4af680:	lea    r8,[rdi+0x10]
  4af684:	cmp    rax,0x3
  4af688:	jbe    4af5ca 
  4af68e:	inc    r9
  4af691:	add    rdi,0x10
  4af695:	mov    rbp,r9
  4af698:	mov    r9,rdi
  4af69b:	jmp    4af6a3 
  4af69d:	nop    DWORD PTR [rax]
  4af6a0:	mov    r9,r8
  4af6a3:	mov    r12,QWORD PTR [rsp+0x8]
  4af6a8:	mov    rdx,QWORD PTR [rsp+0x10]
  4af6ad:	mov    r8,QWORD PTR [rsp+0x18]
  4af6b2:	mov    r15,QWORD PTR [rsp+0x20]
  4af6b7:	mov    rcx,QWORD PTR [rsp+0x28]
  4af6bc:	mov    r10,QWORD PTR [rsp+0x30]
  4af6c1:	mov    rax,QWORD PTR [rsp+0x38]
  4af6c6:	mov    QWORD PTR [rsp+0x98],rax
  4af6ce:	cmp    rdx,r15
  4af6d1:	mov    r13,r15
  4af6d4:	cmovb  r13,rdx
  4af6d8:	mov    rax,QWORD PTR [rsp+0x40]
  4af6dd:	cmp    r13,r10
  4af6e0:	cmovae r13,r10
  4af6e4:	cmp    r13,rax
  4af6e7:	cmovae r13,rax
  4af6eb:	test   r13,r13
  4af6ee:	je     4afc20 
  4af6f4:	mov    QWORD PTR [rsp+0x60],r15
  4af6f9:	mov    QWORD PTR [rsp+0x58],r10
  4af6fe:	mov    QWORD PTR [rsp+0x148],r9
  4af706:	mov    QWORD PTR [rsp+0x150],rbp
  4af70e:	mov    r10,QWORD PTR [rsp+0x100]
  4af716:	mov    r11,QWORD PTR [rsp+0x108]
  4af71e:	mov    rsi,r10
  4af721:	shl    rsi,0x4
  4af725:	add    rsi,r14
  4af728:	mov    QWORD PTR [rsp+0x1a0],rsi
  4af730:	mov    rsi,r11
  4af733:	shl    rsi,0x4
  4af737:	add    rsi,r14
  4af73a:	mov    QWORD PTR [rsp+0x198],rsi
  4af742:	mov    r15,QWORD PTR [rsp+0x110]
  4af74a:	mov    rsi,r15
  4af74d:	shl    rsi,0x4
  4af751:	add    rsi,r14
  4af754:	mov    QWORD PTR [rsp+0x180],rsi
  4af75c:	mov    rbp,QWORD PTR [rsp+0x118]
  4af764:	mov    rsi,rbp
  4af767:	shl    rsi,0x4
  4af76b:	add    rsi,r14
  4af76e:	mov    QWORD PTR [rsp+0x170],rsi
  4af776:	mov    rdi,QWORD PTR [rsp+0x68]
  4af77b:	mov    rsi,QWORD PTR [rdi+0x210]
  4af782:	mov    r9,rcx
  4af785:	mov    ecx,DWORD PTR [rdi+0x218]
  4af78b:	sub    rsi,rcx
  4af78e:	shl    rsi,0x2
  4af792:	add    rsi,QWORD PTR [rdi+0x208]
  4af799:	mov    QWORD PTR [rsp+0x48],r10
  4af79e:	lea    rdi,[r10+r10*2]
  4af7a2:	shl    rdi,0x6
  4af7a6:	mov    rcx,QWORD PTR [rsp+0x138]
  4af7ae:	add    rdi,rcx
  4af7b1:	mov    QWORD PTR [rsp+0x190],rdi
  4af7b9:	mov    QWORD PTR [rsp+0x90],r11
  4af7c1:	lea    rdi,[r11+r11*2]
  4af7c5:	shl    rdi,0x6
  4af7c9:	add    rdi,rcx
  4af7cc:	mov    QWORD PTR [rsp+0x178],rdi
  4af7d4:	lea    rdi,[r15+r15*2]
  4af7d8:	shl    rdi,0x6
  4af7dc:	add    rdi,rcx
  4af7df:	mov    QWORD PTR [rsp+0x168],rdi
  4af7e7:	mov    QWORD PTR [rsp+0x188],rbp
  4af7ef:	lea    rdi,[rbp*2+0x0]
  4af7f7:	add    rdi,rbp
  4af7fa:	shl    rdi,0x6
  4af7fe:	add    rdi,rcx
  4af801:	mov    QWORD PTR [rsp+0x160],rdi
  4af809:	mov    QWORD PTR [rsp+0x140],r13
  4af811:	neg    r13
  4af814:	mov    QWORD PTR [rsp+0x1a8],r13
  4af81c:	neg    eax
  4af81e:	movzx  eax,ax
  4af821:	mov    QWORD PTR [rsp+0x158],rax
  4af829:	mov    rcx,rdx
  4af82c:	mov    r10,r8
  4af82f:	mov    r8d,DWORD PTR [rsp+0xc8]
  4af837:	mov    r13,r12
  4af83a:	mov    r12d,DWORD PTR [rsp+0xd8]
  4af842:	mov    r11d,DWORD PTR [rsp+0xe8]
  4af84a:	mov    eax,DWORD PTR [rsp+0xf8]
  4af851:	mov    edi,0x1
  4af856:	mov    QWORD PTR [rsp+0x1c0],r9
  4af85e:	mov    QWORD PTR [rsp+0x70],r9
  4af863:	mov    QWORD PTR [rsp+0x1b8],r10
  4af86b:	mov    QWORD PTR [rsp+0x78],r10
  4af870:	mov    QWORD PTR [rsp+0x1b0],r13
  4af878:	mov    rdx,r13
  4af87b:	mov    QWORD PTR [rsp+0x50],rcx
  4af880:	mov    QWORD PTR [rsp+0xa8],rcx
  4af888:	jmp    4af8b4 
  4af88a:	nop    WORD PTR [rax+rax*1+0x0]
  4af890:	test   bpl,bpl
  4af893:	jne    4afc55 
  4af899:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4af8a1:	add    rcx,rdi
  4af8a4:	inc    rcx
  4af8a7:	inc    rdi
  4af8aa:	cmp    rcx,0x1
  4af8ae:	je     4afbd0 
  4af8b4:	mov    rcx,QWORD PTR [rsp+0x1b0]
  4af8bc:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4af8c1:	mov    r9,QWORD PTR [rsp+0x1b8]
  4af8c9:	movzx  r9d,BYTE PTR [r9+rdi*1-0x1]
  4af8cf:	mov    r10,QWORD PTR [rsp+0x1c0]
  4af8d7:	movzx  r13d,BYTE PTR [r10+rdi*1-0x1]
  4af8dd:	mov    r10,QWORD PTR [rsp+0x98]
  4af8e5:	movzx  ebp,BYTE PTR [r10+rdi*1-0x1]
  4af8eb:	mov    r10,QWORD PTR [rsp+0x68]
  4af8f0:	movzx  ecx,WORD PTR [r10+rcx*2]
  4af8f5:	movsxd r8,r8d
  4af8f8:	add    rcx,rsi
  4af8fb:	mov    r8d,DWORD PTR [rcx+r8*4]
  4af8ff:	movzx  ecx,WORD PTR [r10+r9*2]
  4af904:	movsxd r9,r12d
  4af907:	add    rcx,rsi
  4af90a:	mov    r12d,DWORD PTR [rcx+r9*4]
  4af90e:	movzx  ecx,WORD PTR [r10+r13*2]
  4af913:	movsxd r9,r11d
  4af916:	add    rcx,rsi
  4af919:	mov    r11d,DWORD PTR [rcx+r9*4]
  4af91d:	movzx  ecx,WORD PTR [r10+rbp*2]
  4af922:	cdqe
  4af924:	add    rcx,rsi
  4af927:	mov    eax,DWORD PTR [rcx+rax*4]
  4af92a:	mov    ecx,r12d
  4af92d:	or     ecx,r8d
  4af930:	or     ecx,r11d
  4af933:	or     ecx,eax
  4af935:	jns    4af899 
  4af93b:	test   r8d,r8d
  4af93e:	mov    rcx,QWORD PTR [rsp+0x90]
  4af946:	js     4af958 
  4af948:	xor    ebp,ebp
  4af94a:	test   r12d,r12d
  4af94d:	jns    4afa80 
  4af953:	jmp    4af9f6 
  4af958:	mov    rbp,QWORD PTR [rsp+0x48]
  4af95d:	cmp    rbp,rbx
  4af960:	jae    4b0014 
  4af966:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4af96e:	mov    r9,QWORD PTR [rcx+0x8]
  4af972:	mov    r10,QWORD PTR [rsp+0x80]
  4af97a:	mov    rcx,QWORD PTR [r10+rbp*8]
  4af97e:	lea    r13,[rcx+0x1]
  4af982:	mov    QWORD PTR [r10+rbp*8],r13
  4af986:	cmp    rcx,0x18
  4af98a:	jae    4affe0 
  4af990:	sub    r9d,DWORD PTR [rsp+0xa8]
  4af998:	add    r9d,edi
  4af99b:	mov    r10,QWORD PTR [rsp+0x190]
  4af9a3:	mov    DWORD PTR [r10+rcx*8],r8d
  4af9a7:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4af9ad:	cmp    r13,0x18
  4af9b1:	jne    4af9e3 
  4af9b3:	mov    bpl,0x1
  4af9b6:	mov    edx,0x1
  4af9bb:	mov    QWORD PTR [rsp+0x50],0x0
  4af9c4:	mov    QWORD PTR [rsp+0xa8],0x0
  4af9d0:	mov    rcx,QWORD PTR [rsp+0x90]
  4af9d8:	test   r12d,r12d
  4af9db:	jns    4afa80 
  4af9e1:	jmp    4af9f6 
  4af9e3:	xor    ebp,ebp
  4af9e5:	mov    rcx,QWORD PTR [rsp+0x90]
  4af9ed:	test   r12d,r12d
  4af9f0:	jns    4afa80 
  4af9f6:	cmp    rcx,rbx
  4af9f9:	jae    4afff5 
  4af9ff:	mov    r14d,ebp
  4afa02:	mov    rbp,r15
  4afa05:	mov    r15,rdx
  4afa08:	mov    rdx,QWORD PTR [rsp+0x198]
  4afa10:	mov    r9,QWORD PTR [rdx+0x8]
  4afa14:	mov    r10,QWORD PTR [rsp+0x80]
  4afa1c:	mov    rdx,rcx
  4afa1f:	mov    rcx,QWORD PTR [r10+rcx*8]
  4afa23:	lea    r13,[rcx+0x1]
  4afa27:	mov    QWORD PTR [r10+rdx*8],r13
  4afa2b:	cmp    rcx,0x17
  4afa2f:	ja     4affe0 
  4afa35:	sub    r9d,DWORD PTR [rsp+0x60]
  4afa3a:	add    r9d,edi
  4afa3d:	mov    rdx,QWORD PTR [rsp+0x178]
  4afa45:	mov    DWORD PTR [rdx+rcx*8],r12d
  4afa49:	mov    WORD PTR [rdx+rcx*8+0x4],r9w
  4afa4f:	cmp    r13,0x18
  4afa53:	mov    rdx,r15
  4afa56:	mov    r15,rbp
  4afa59:	mov    ebp,r14d
  4afa5c:	mov    r14,QWORD PTR [rsp+0xb0]
  4afa64:	jne    4afa80 
  4afa66:	mov    bpl,0x1
  4afa69:	mov    ecx,0x1
  4afa6e:	mov    QWORD PTR [rsp+0x78],rcx
  4afa73:	mov    QWORD PTR [rsp+0x60],0x0
  4afa7c:	nop    DWORD PTR [rax+0x0]
  4afa80:	test   r11d,r11d
  4afa83:	jns    4afaf0 
  4afa85:	cmp    r15,rbx
  4afa88:	jae    4b000f 
  4afa8e:	mov    rcx,QWORD PTR [rsp+0x180]
  4afa96:	mov    r9,QWORD PTR [rcx+0x8]
  4afa9a:	mov    r10,QWORD PTR [rsp+0x80]
  4afaa2:	mov    rcx,QWORD PTR [r10+r15*8]
  4afaa6:	lea    r13,[rcx+0x1]
  4afaaa:	mov    QWORD PTR [r10+r15*8],r13
  4afaae:	cmp    rcx,0x17
  4afab2:	ja     4affe0 
  4afab8:	sub    r9d,DWORD PTR [rsp+0x58]
  4afabd:	add    r9d,edi
  4afac0:	mov    r10,QWORD PTR [rsp+0x168]
  4afac8:	mov    DWORD PTR [r10+rcx*8],r11d
  4afacc:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4afad2:	cmp    r13,0x18
  4afad6:	jne    4afaf0 
  4afad8:	mov    bpl,0x1
  4afadb:	mov    ecx,0x1
  4afae0:	mov    QWORD PTR [rsp+0x70],rcx
  4afae5:	mov    QWORD PTR [rsp+0x58],0x0
  4afaee:	xchg   ax,ax
  4afaf0:	test   eax,eax
  4afaf2:	jns    4af890 
  4afaf8:	mov    rcx,QWORD PTR [rsp+0x188]
  4afb00:	cmp    rcx,rbx
  4afb03:	jae    4afff5 
  4afb09:	mov    r14d,ebp
  4afb0c:	mov    r9,QWORD PTR [rsp+0x170]
  4afb14:	mov    r9,QWORD PTR [r9+0x8]
  4afb18:	mov    r10,QWORD PTR [rsp+0x80]
  4afb20:	mov    rbp,rcx
  4afb23:	mov    rcx,QWORD PTR [r10+rcx*8]
  4afb27:	lea    r13,[rcx+0x1]
  4afb2b:	mov    QWORD PTR [r10+rbp*8],r13
  4afb2f:	cmp    rcx,0x17
  4afb33:	ja     4affe0 
  4afb39:	mov    r10,QWORD PTR [rsp+0x158]
  4afb41:	add    r10d,edi
  4afb44:	add    r9d,r10d
  4afb47:	mov    r10,QWORD PTR [rsp+0x160]
  4afb4f:	mov    DWORD PTR [r10+rcx*8],eax
  4afb53:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4afb59:	cmp    r13,0x18
  4afb5d:	mov    ebp,r14d
  4afb60:	mov    r14,QWORD PTR [rsp+0xb0]
  4afb68:	jne    4af890 
  4afb6e:	mov    QWORD PTR [rsp+0x8],rdx
  4afb73:	mov    rcx,QWORD PTR [rsp+0x50]
  4afb78:	mov    QWORD PTR [rsp+0x10],rcx
  4afb7d:	mov    r15,QWORD PTR [rsp+0x60]
  4afb82:	mov    QWORD PTR [rsp+0x20],r15
  4afb87:	mov    rsi,QWORD PTR [rsp+0x78]
  4afb8c:	mov    QWORD PTR [rsp+0x18],rsi
  4afb91:	mov    r10,QWORD PTR [rsp+0x58]
  4afb96:	mov    QWORD PTR [rsp+0x30],r10
  4afb9b:	mov    r9,rdx
  4afb9e:	mov    rdx,QWORD PTR [rsp+0x70]
  4afba3:	mov    QWORD PTR [rsp+0x28],rdx
  4afba8:	mov    QWORD PTR [rsp+0x38],0x1
  4afbb1:	mov    QWORD PTR [rsp+0x40],0x0
  4afbba:	mov    ecx,0x1
  4afbbf:	mov    QWORD PTR [rsp+0x98],rcx
  4afbc7:	jmp    4afc8f 
  4afbcc:	nop    DWORD PTR [rax+0x0]
  4afbd0:	mov    QWORD PTR [rsp+0x8],rdx
  4afbd5:	mov    rcx,QWORD PTR [rsp+0x50]
  4afbda:	mov    QWORD PTR [rsp+0x10],rcx
  4afbdf:	mov    r15,QWORD PTR [rsp+0x60]
  4afbe4:	mov    QWORD PTR [rsp+0x20],r15
  4afbe9:	mov    rsi,QWORD PTR [rsp+0x78]
  4afbee:	mov    QWORD PTR [rsp+0x18],rsi
  4afbf3:	mov    r10,QWORD PTR [rsp+0x58]
  4afbf8:	mov    QWORD PTR [rsp+0x30],r10
  4afbfd:	mov    r9,rdx
  4afc00:	mov    rdx,QWORD PTR [rsp+0x70]
  4afc05:	mov    QWORD PTR [rsp+0x28],rdx
  4afc0a:	mov    rdi,QWORD PTR [rsp+0x140]
  4afc12:	jmp    4afc8f 
  4afc14:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afc20:	xor    edi,edi
  4afc22:	test   rdx,rdx
  4afc25:	jne    4afce4 
  4afc2b:	nop    DWORD PTR [rax+rax*1+0x0]
  4afc30:	test   r15,r15
  4afc33:	jne    4afd06 
  4afc39:	test   r10,r10
  4afc3c:	jne    4afd2b 
  4afc42:	mov    rdx,QWORD PTR [rsp+0x40]
  4afc47:	test   rdx,rdx
  4afc4a:	jne    4afd55 
  4afc50:	jmp    4af37c 
  4afc55:	mov    QWORD PTR [rsp+0x8],rdx
  4afc5a:	mov    rcx,QWORD PTR [rsp+0x50]
  4afc5f:	mov    QWORD PTR [rsp+0x10],rcx
  4afc64:	mov    r15,QWORD PTR [rsp+0x60]
  4afc69:	mov    QWORD PTR [rsp+0x20],r15
  4afc6e:	mov    rsi,QWORD PTR [rsp+0x78]
  4afc73:	mov    QWORD PTR [rsp+0x18],rsi
  4afc78:	mov    r10,QWORD PTR [rsp+0x58]
  4afc7d:	mov    QWORD PTR [rsp+0x30],r10
  4afc82:	mov    r9,rdx
  4afc85:	mov    rdx,QWORD PTR [rsp+0x70]
  4afc8a:	mov    QWORD PTR [rsp+0x28],rdx
  4afc8f:	mov    DWORD PTR [rsp+0xc8],r8d
  4afc97:	mov    DWORD PTR [rsp+0xd8],r12d
  4afc9f:	mov    DWORD PTR [rsp+0xe8],r11d
  4afca7:	mov    DWORD PTR [rsp+0xf8],eax
  4afcae:	mov    rcx,rdx
  4afcb1:	mov    r8,rsi
  4afcb4:	mov    r12,r9
  4afcb7:	mov    esi,DWORD PTR [rsp+0xa4]
  4afcbe:	mov    r11,QWORD PTR [rsp+0x88]
  4afcc6:	mov    rbp,QWORD PTR [rsp+0x150]
  4afcce:	mov    r9,QWORD PTR [rsp+0x148]
  4afcd6:	mov    rdx,QWORD PTR [rsp+0x50]
  4afcdb:	test   rdx,rdx
  4afcde:	je     4afc30 
  4afce4:	mov    rax,rdx
  4afce7:	sub    rax,rdi
  4afcea:	jb     4affab 
  4afcf0:	add    r12,rdi
  4afcf3:	mov    QWORD PTR [rsp+0x8],r12
  4afcf8:	mov    QWORD PTR [rsp+0x10],rax
  4afcfd:	test   r15,r15
  4afd00:	je     4afc39 
  4afd06:	mov    rax,r15
  4afd09:	mov    rdx,r15
  4afd0c:	sub    rax,rdi
  4afd0f:	jb     4affab 
  4afd15:	add    r8,rdi
  4afd18:	mov    QWORD PTR [rsp+0x18],r8
  4afd1d:	mov    QWORD PTR [rsp+0x20],rax
  4afd22:	test   r10,r10
  4afd25:	je     4afc42 
  4afd2b:	mov    rax,r10
  4afd2e:	mov    rdx,r10
  4afd31:	sub    rax,rdi
  4afd34:	jb     4affab 
  4afd3a:	add    rcx,rdi
  4afd3d:	mov    QWORD PTR [rsp+0x28],rcx
  4afd42:	mov    QWORD PTR [rsp+0x30],rax
  4afd47:	mov    rdx,QWORD PTR [rsp+0x40]
  4afd4c:	test   rdx,rdx
  4afd4f:	je     4af37c 
  4afd55:	mov    rax,rdx
  4afd58:	sub    rax,rdi
  4afd5b:	jb     4affab 
  4afd61:	mov    rcx,QWORD PTR [rsp+0x98]
  4afd69:	add    rcx,rdi
  4afd6c:	mov    QWORD PTR [rsp+0x38],rcx
  4afd71:	mov    QWORD PTR [rsp+0x40],rax
  4afd76:	jmp    4af37c 
  4afd7b:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4afd83:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4afd8b:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4afd93:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4afd9b:	movups XMMWORD PTR [rsp+0x230],xmm3
  4afda3:	movups XMMWORD PTR [rsp+0x220],xmm2
  4afdab:	movups XMMWORD PTR [rsp+0x210],xmm1
  4afdb3:	movups XMMWORD PTR [rsp+0x200],xmm0
  4afdbb:	mov    QWORD PTR [rsp+0x240],0x0
  4afdc7:	xor    r12d,r12d
  4afdca:	jmp    4afe5d 
  4afdcf:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4afdd7:	mov    QWORD PTR [rsp+0x1c8],rdi
  4afddf:	cmp    rdi,rbx
  4afde2:	jae    4b0029 
  4afde8:	shl    rdi,0x4
  4afdec:	mov    rsi,QWORD PTR [r14+rdi*1]
  4afdf0:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4afdf5:	mov    rcx,rdx
  4afdf8:	sub    rcx,r8
  4afdfb:	lea    rax,[rsp+0x128]
  4afe03:	mov    QWORD PTR [rsp+0x1d0],rax
  4afe0b:	lea    rax,[rsp+0xb8]
  4afe13:	mov    QWORD PTR [rsp+0x1d8],rax
  4afe1b:	lea    rax,[rsp+0x1c8]
  4afe23:	mov    QWORD PTR [rsp+0x1e0],rax
  4afe2b:	mov    rdi,QWORD PTR [rsp+0x68]
  4afe30:	mov    QWORD PTR [rsp+0x1e8],rdi
  4afe38:	lea    r8,[rsp+0x1d0]
  4afe40:	lea    r9,[rip+0x1e6ba1]        # 6969e8 
  4afe47:	call   60f1f0 
  4afe4c:	nop    DWORD PTR [rax+0x0]
  4afe50:	inc    r12
  4afe53:	cmp    r12,0x4
  4afe57:	je     4aff99 
  4afe5d:	mov    rax,r12
  4afe60:	shl    rax,0x4
  4afe64:	lea    rdx,[rsp+0x200]
  4afe6c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4afe70:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4afe74:	mov    QWORD PTR [rsp+0xb8],r12
  4afe7c:	mov    r8,QWORD PTR [rsp+rax*1+0x10]
  4afe81:	cmp    r8,0x40
  4afe85:	jb     4afec0 
  4afe87:	mov    rdi,QWORD PTR [rsp+0x68]
  4afe8c:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4afe93:	add    rsi,QWORD PTR [rdi+0x270]
  4afe9a:	mov    rdi,r8
  4afe9d:	shr    rdi,0x2
  4afea1:	cmp    rsi,rdi
  4afea4:	ja     4afec5 
  4afea6:	mov    rsi,QWORD PTR [rsp+0x68]
  4afeab:	cmp    QWORD PTR [rsi+0x298],0x0
  4afeb3:	jne    4afec5 
  4afeb5:	jmp    4afdcf 
  4afeba:	nop    WORD PTR [rax+rax*1+0x0]
  4afec0:	test   r8,r8
  4afec3:	je     4afe50 
  4afec5:	add    rax,rsp
  4afec8:	add    rax,0x8
  4afecc:	mov    rsi,QWORD PTR [rax]
  4afecf:	mov    r9d,0x1
  4afed5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afee0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4afee6:	movzx  eax,WORD PTR [rcx+rax*2]
  4afeea:	mov    rdi,QWORD PTR [rcx+0x210]
  4afef1:	mov    r10d,DWORD PTR [rcx+0x218]
  4afef8:	sub    rdi,r10
  4afefb:	shl    rdi,0x2
  4afeff:	add    rdi,QWORD PTR [rcx+0x208]
  4aff06:	movsxd rdx,edx
  4aff09:	add    rdi,rax
  4aff0c:	mov    edx,DWORD PTR [rdi+rdx*4]
  4aff0f:	test   edx,edx
  4aff11:	jns    4aff88 
  4aff13:	mov    rax,QWORD PTR [rsp+0xb8]
  4aff1b:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4aff23:	cmp    rdi,rbx
  4aff26:	jae    4affd0 
  4aff2c:	mov    r10,rdi
  4aff2f:	shl    r10,0x4
  4aff33:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4aff38:	shl    rax,0x4
  4aff3c:	mov    rbp,QWORD PTR [rsp+rax*1+0x10]
  4aff41:	mov    r15,QWORD PTR [rsp+0x128]
  4aff49:	mov    r11,QWORD PTR [rsp+0x130]
  4aff51:	mov    rax,QWORD PTR [r15+rdi*8]
  4aff55:	lea    r13,[rax+0x1]
  4aff59:	mov    QWORD PTR [r15+rdi*8],r13
  4aff5d:	cmp    rax,0x18
  4aff61:	jae    4affbb 
  4aff63:	sub    r10d,ebp
  4aff66:	add    r10d,r9d
  4aff69:	lea    rdi,[rdi+rdi*2]
  4aff6d:	shl    rdi,0x6
  4aff71:	add    r11,rdi
  4aff74:	mov    DWORD PTR [r11+rax*8],edx
  4aff78:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4aff7e:	cmp    r13,0x18
  4aff82:	je     4afe50 
  4aff88:	cmp    r8,r9
  4aff8b:	je     4afe50 
  4aff91:	inc    r9
  4aff94:	jmp    4afee0 
  4aff99:	add    rsp,0x248
  4affa0:	pop    rbx
  4affa1:	pop    r12
  4affa3:	pop    r13
  4affa5:	pop    r14
  4affa7:	pop    r15
  4affa9:	pop    rbp
  4affaa:	ret
  4affab:	lea    rcx,[rip+0x1e693e]        # 6968f0 
  4affb2:	mov    rsi,rdx
  4affb5:	call   QWORD PTR [rip+0x1efc85]        # 69fc40 
  4affbb:	lea    rdx,[rip+0x1e8cbe]        # 698c80 
  4affc2:	mov    esi,0x18
  4affc7:	mov    rdi,rax
  4affca:	call   QWORD PTR [rip+0x1efc38]        # 69fc08 
  4affd0:	lea    rdx,[rip+0x1e8c31]        # 698c08 
  4affd7:	mov    rsi,rbx
  4affda:	call   QWORD PTR [rip+0x1efc28]        # 69fc08 
  4affe0:	lea    rdx,[rip+0x1e8c99]        # 698c80 
  4affe7:	mov    esi,0x18
  4affec:	mov    rdi,rcx
  4affef:	call   QWORD PTR [rip+0x1efc13]        # 69fc08 
  4afff5:	mov    QWORD PTR [rsp+0x48],rcx
  4afffa:	lea    rdx,[rip+0x1e8c07]        # 698c08 
  4b0001:	mov    rdi,QWORD PTR [rsp+0x48]
  4b0006:	mov    rsi,rbx
  4b0009:	call   QWORD PTR [rip+0x1efbf9]        # 69fc08 
  4b000f:	mov    QWORD PTR [rsp+0x48],r15
  4b0014:	lea    rdx,[rip+0x1e8bed]        # 698c08 
  4b001b:	mov    rdi,QWORD PTR [rsp+0x48]
  4b0020:	mov    rsi,rbx
  4b0023:	call   QWORD PTR [rip+0x1efbdf]        # 69fc08 
  4b0029:	lea    rdx,[rip+0x1e68d8]        # 696908 
  4b0030:	mov    rsi,rbx
  4b0033:	call   QWORD PTR [rip+0x1efbcf]        # 69fc08 
  4b0039:	lea    r8,[rip+0x1ebd90]        # 69bdd0 
  4b0040:	mov    rsi,rcx
  4b0043:	mov    rdx,rax
  4b0046:	call   QWORD PTR [rip+0x1efd54]        # 69fda0 
  4b004c:	lea    r8,[rip+0x1ebd95]        # 69bde8 
  4b0053:	mov    rsi,rcx
  4b0056:	call   QWORD PTR [rip+0x1efd44]        # 69fda0 
