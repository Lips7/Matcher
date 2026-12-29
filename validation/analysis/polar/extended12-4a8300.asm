
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

00000000004a8300 :
  4a8300:	push   rbp
  4a8301:	push   r15
  4a8303:	push   r14
  4a8305:	push   r13
  4a8307:	push   r12
  4a8309:	push   rbx
  4a830a:	sub    rsp,0x158
  4a8311:	mov    QWORD PTR [rsp+0x8],r9
  4a8316:	mov    QWORD PTR [rsp+0x18],r8
  4a831b:	mov    rbp,rdx
  4a831e:	mov    DWORD PTR [rsp+0xac],esi
  4a8325:	mov    r12,rdi
  4a8328:	mov    QWORD PTR [rsp+0xb0],rdi
  4a8330:	mov    QWORD PTR [rsp+0xb8],0x0
  4a833c:	mov    QWORD PTR [rsp+0xc0],rdi
  4a8344:	mov    QWORD PTR [rsp+0xc8],0x0
  4a8350:	mov    QWORD PTR [rsp+0xd0],rdi
  4a8358:	mov    QWORD PTR [rsp+0xd8],0x0
  4a8364:	mov    QWORD PTR [rsp+0xe0],rdi
  4a836c:	mov    QWORD PTR [rsp+0xe8],0x0
  4a8378:	pxor   xmm0,xmm0
  4a837c:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4a8385:	movdqa XMMWORD PTR [rsp+0xf0],xmm0
  4a838e:	mov    QWORD PTR [rsp+0x40],0x1
  4a8397:	mov    QWORD PTR [rsp+0x48],0x0
  4a83a0:	mov    QWORD PTR [rsp+0x50],0x1
  4a83a9:	mov    QWORD PTR [rsp+0x58],0x0
  4a83b2:	mov    QWORD PTR [rsp+0x60],0x1
  4a83bb:	mov    QWORD PTR [rsp+0x68],0x0
  4a83c4:	mov    QWORD PTR [rsp+0x70],0x1
  4a83cd:	mov    QWORD PTR [rsp+0x78],0x0
  4a83d6:	mov    QWORD PTR [rsp+0x10],rcx
  4a83db:	shl    rcx,0x4
  4a83df:	add    rcx,rdx
  4a83e2:	mov    QWORD PTR [rsp+0x118],rcx
  4a83ea:	mov    QWORD PTR [rsp+0x98],0x0
  4a83f6:	test   BYTE PTR [rsp+0xac],0x1
  4a83fe:	je     4a8640 
  4a8404:	mov    eax,0x4
  4a8409:	xor    esi,esi
  4a840b:	mov    r14,QWORD PTR [rsp+0x118]
  4a8413:	movabs r15,0x8080808080808080
  4a841d:	mov    r13,QWORD PTR [rsp+0x98]
  4a8425:	lea    r8,[rsi*8+0x4]
  4a842d:	inc    rsi
  4a8430:	neg    rax
  4a8433:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8440:	cmp    QWORD PTR [rsp+r8*2+0x40],0x0
  4a8446:	je     4a8473 
  4a8448:	add    r8,0x8
  4a844c:	lea    rcx,[rax+rsi*1]
  4a8450:	inc    rcx
  4a8453:	inc    rsi
  4a8456:	cmp    rcx,0x1
  4a845a:	jne    4a8440 
  4a845c:	jmp    4a8720 
  4a8461:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8470:	inc    r13
  4a8473:	cmp    rbp,r14
  4a8476:	je     4a8e58 
  4a847c:	mov    rax,rbp
  4a847f:	add    rbp,0x10
  4a8483:	mov    rcx,QWORD PTR [rax+0x8]
  4a8487:	test   rcx,rcx
  4a848a:	je     4a8470 
  4a848c:	mov    rdi,QWORD PTR [rax]
  4a848f:	cmp    BYTE PTR [rdi],0x0
  4a8492:	js     4a863b 
  4a8498:	mov    rdx,rcx
  4a849b:	and    rdx,0xffffffffffffffc0
  4a849f:	lea    r9,[rdi+rdx*1]
  4a84a3:	test   rdx,rdx
  4a84a6:	je     4a84f2 
  4a84a8:	xor    eax,eax
  4a84aa:	nop    WORD PTR [rax+rax*1+0x0]
  4a84b0:	lea    r10,[rdi+rax*1]
  4a84b4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4a84b9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4a84bf:	por    xmm1,xmm0
  4a84c3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4a84c9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4a84cf:	por    xmm2,xmm0
  4a84d3:	por    xmm2,xmm1
  4a84d7:	pmovmskb r11d,xmm2
  4a84dc:	test   r11d,r11d
  4a84df:	jne    4a85e0 
  4a84e5:	add    rax,0x40
  4a84e9:	add    r10,0x40
  4a84ed:	cmp    r10,r9
  4a84f0:	jne    4a84b0 
  4a84f2:	mov    rax,rcx
  4a84f5:	movabs r10,0x7fffffffffffffc0
  4a84ff:	and    rax,r10
  4a8502:	add    rax,rdi
  4a8505:	mov    r10,rcx
  4a8508:	and    r10,0x38
  4a850c:	je     4a8533 
  4a850e:	xor    r11d,r11d
  4a8511:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8520:	test   QWORD PTR [rax+r11*1],r15
  4a8524:	jne    4a85b7 
  4a852a:	add    r11,0x8
  4a852e:	cmp    r10,r11
  4a8531:	jne    4a8520 
  4a8533:	mov    r11d,ecx
  4a8536:	and    r11d,0x7
  4a853a:	je     4a8470 
  4a8540:	cmp    BYTE PTR [rax+r10*1],0x0
  4a8545:	js     4a85b7 
  4a8547:	cmp    r11d,0x1
  4a854b:	je     4a8470 
  4a8551:	cmp    BYTE PTR [rax+r10*1+0x1],0x0
  4a8557:	js     4a85b7 
  4a8559:	cmp    r11d,0x2
  4a855d:	je     4a8470 
  4a8563:	cmp    BYTE PTR [rax+r10*1+0x2],0x0
  4a8569:	js     4a85b7 
  4a856b:	cmp    r11d,0x3
  4a856f:	je     4a8470 
  4a8575:	cmp    BYTE PTR [rax+r10*1+0x3],0x0
  4a857b:	js     4a85b7 
  4a857d:	cmp    r11d,0x4
  4a8581:	je     4a8470 
  4a8587:	cmp    BYTE PTR [rax+r10*1+0x4],0x0
  4a858d:	js     4a85b7 
  4a858f:	cmp    r11d,0x5
  4a8593:	je     4a8470 
  4a8599:	cmp    BYTE PTR [rax+r10*1+0x5],0x0
  4a859f:	js     4a85b7 
  4a85a1:	cmp    r11d,0x6
  4a85a5:	je     4a8470 
  4a85ab:	cmp    BYTE PTR [rax+r10*1+0x6],0x0
  4a85b1:	jns    4a8470 
  4a85b7:	test   rdx,rdx
  4a85ba:	je     4a85cb 
  4a85bc:	cmp    rdx,rcx
  4a85bf:	je     4a85cb 
  4a85c1:	cmp    BYTE PTR [r9],0xc0
  4a85c5:	jl     4a91b4 
  4a85cb:	and    ecx,0x3f
  4a85ce:	mov    r10,r9
  4a85d1:	jmp    4a85fe 
  4a85d3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a85e0:	test   rax,rax
  4a85e3:	je     4a85fb 
  4a85e5:	cmp    rcx,rax
  4a85e8:	jbe    4a85f5 
  4a85ea:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4a85ee:	jge    4a85fb 
  4a85f0:	jmp    4a9153 
  4a85f5:	jne    4a9153 
  4a85fb:	sub    rcx,rax
  4a85fe:	mov    QWORD PTR [rsp+r8*2+0xb0],0x0
  4a860a:	mov    QWORD PTR [rsp+rsi*8+0xe8],r13
  4a8612:	inc    r13
  4a8615:	mov    QWORD PTR [rsp+r8*2+0x38],r10
  4a861a:	mov    QWORD PTR [rsp+r8*2+0x40],rcx
  4a861f:	cmp    rsi,0x5
  4a8623:	mov    eax,0x4
  4a8628:	cmovae rax,rsi
  4a862c:	cmp    rsi,0x3
  4a8630:	jbe    4a8425 
  4a8636:	jmp    4a8720 
  4a863b:	mov    r10,rdi
  4a863e:	jmp    4a85fe 
  4a8640:	mov    edx,0x4
  4a8645:	xor    eax,eax
  4a8647:	mov    r9,QWORD PTR [rsp+0x118]
  4a864f:	mov    r13,QWORD PTR [rsp+0x98]
  4a8657:	lea    rcx,[rax*8+0x4]
  4a865f:	inc    rax
  4a8662:	neg    rdx
  4a8665:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8670:	cmp    QWORD PTR [rsp+rcx*2+0x40],0x0
  4a8676:	je     4a86a0 
  4a8678:	add    rcx,0x8
  4a867c:	lea    rsi,[rdx+rax*1]
  4a8680:	inc    rsi
  4a8683:	inc    rax
  4a8686:	cmp    rsi,0x1
  4a868a:	jne    4a8670 
  4a868c:	jmp    4a8720 
  4a8691:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a86a0:	cmp    rbp,r9
  4a86a3:	je     4a8e58 
  4a86a9:	mov    rsi,r13
  4a86ac:	mov    rdi,rbp
  4a86af:	nop
  4a86b0:	mov    rdx,QWORD PTR [rdi+0x8]
  4a86b4:	test   rdx,rdx
  4a86b7:	jne    4a86d0 
  4a86b9:	add    rdi,0x10
  4a86bd:	inc    rsi
  4a86c0:	cmp    rdi,r9
  4a86c3:	jne    4a86b0 
  4a86c5:	jmp    4a8e58 
  4a86ca:	nop    WORD PTR [rax+rax*1+0x0]
  4a86d0:	mov    r8,QWORD PTR [rdi]
  4a86d3:	lea    r13,[rsi+0x1]
  4a86d7:	mov    QWORD PTR [rsp+rcx*2+0xb0],0x0
  4a86e3:	mov    QWORD PTR [rsp+rax*8+0xe8],rsi
  4a86eb:	mov    QWORD PTR [rsp+rcx*2+0x38],r8
  4a86f0:	mov    QWORD PTR [rsp+rcx*2+0x40],rdx
  4a86f5:	cmp    rax,0x5
  4a86f9:	mov    edx,0x4
  4a86fe:	cmovae rdx,rax
  4a8702:	lea    rbp,[rdi+0x10]
  4a8706:	cmp    rax,0x3
  4a870a:	jbe    4a8657 
  4a8710:	inc    rsi
  4a8713:	add    rdi,0x10
  4a8717:	mov    r13,rsi
  4a871a:	mov    rbp,rdi
  4a871d:	nop    DWORD PTR [rax]
  4a8720:	mov    QWORD PTR [rsp+0x98],r13
  4a8728:	mov    r9,QWORD PTR [rsp+0x40]
  4a872d:	mov    r14,QWORD PTR [rsp+0x48]
  4a8732:	mov    r13,QWORD PTR [rsp+0x50]
  4a8737:	mov    rcx,QWORD PTR [rsp+0x58]
  4a873c:	mov    rax,QWORD PTR [rsp+0x60]
  4a8741:	mov    QWORD PTR [rsp+0x88],rax
  4a8749:	mov    r10,QWORD PTR [rsp+0x68]
  4a874e:	mov    rax,QWORD PTR [rsp+0x70]
  4a8753:	mov    QWORD PTR [rsp+0x90],rax
  4a875b:	cmp    r14,rcx
  4a875e:	mov    rax,rcx
  4a8761:	cmovb  rax,r14
  4a8765:	mov    r11,QWORD PTR [rsp+0x78]
  4a876a:	cmp    rax,r10
  4a876d:	cmovae rax,r10
  4a8771:	cmp    rax,r11
  4a8774:	cmovae rax,r11
  4a8778:	cmp    rax,0x100
  4a877e:	mov    ebx,0x100
  4a8783:	cmovb  rbx,rax
  4a8787:	test   rax,rax
  4a878a:	je     4a89a0 
  4a8790:	mov    QWORD PTR [rsp+0x80],r11
  4a8798:	mov    QWORD PTR [rsp+0x20],r10
  4a879d:	mov    QWORD PTR [rsp+0x150],rbp
  4a87a5:	mov    r11,QWORD PTR [r12+0x210]
  4a87ad:	mov    eax,DWORD PTR [r12+0x218]
  4a87b5:	sub    r11,rax
  4a87b8:	shl    r11,0x2
  4a87bc:	add    r11,QWORD PTR [r12+0x208]
  4a87c4:	mov    rdx,QWORD PTR [rsp+0xb8]
  4a87cc:	mov    rsi,QWORD PTR [rsp+0xc8]
  4a87d4:	mov    rdi,QWORD PTR [rsp+0xd8]
  4a87dc:	mov    r8,QWORD PTR [rsp+0xe8]
  4a87e4:	mov    rax,QWORD PTR [rsp+0xf0]
  4a87ec:	mov    QWORD PTR [rsp],rax
  4a87f0:	mov    rax,QWORD PTR [rsp+0xf8]
  4a87f8:	mov    QWORD PTR [rsp+0x128],rax
  4a8800:	mov    rax,QWORD PTR [rsp+0x100]
  4a8808:	mov    QWORD PTR [rsp+0x110],rax
  4a8810:	mov    QWORD PTR [rsp+0x148],rbx
  4a8818:	mov    r10,rbx
  4a881b:	neg    r10
  4a881e:	mov    r15d,0x1
  4a8824:	mov    QWORD PTR [rsp+0x30],r13
  4a8829:	mov    QWORD PTR [rsp+0x28],r9
  4a882e:	mov    QWORD PTR [rsp+0x38],rcx
  4a8833:	mov    QWORD PTR [rsp+0x120],rcx
  4a883b:	mov    QWORD PTR [rsp+0xa0],r14
  4a8843:	jmp    4a8864 
  4a8845:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8850:	lea    rax,[r10+r15*1]
  4a8854:	inc    rax
  4a8857:	inc    r15
  4a885a:	cmp    rax,0x1
  4a885e:	je     4a89c0 
  4a8864:	movzx  eax,BYTE PTR [r9+r15*1-0x1]
  4a886a:	movzx  ecx,BYTE PTR [r13+r15*1-0x1]
  4a8870:	mov    rbx,QWORD PTR [rsp+0x88]
  4a8878:	movzx  ebp,BYTE PTR [rbx+r15*1-0x1]
  4a887e:	mov    rbx,QWORD PTR [rsp+0x90]
  4a8886:	movzx  ebx,BYTE PTR [rbx+r15*1-0x1]
  4a888c:	movzx  eax,WORD PTR [r12+rax*2]
  4a8891:	add    rax,r11
  4a8894:	movsxd rdx,DWORD PTR [rax+rdx*4]
  4a8898:	movzx  eax,WORD PTR [r12+rcx*2]
  4a889d:	add    rax,r11
  4a88a0:	movsxd rsi,DWORD PTR [rax+rsi*4]
  4a88a4:	movzx  eax,WORD PTR [r12+rbp*2]
  4a88a9:	add    rax,r11
  4a88ac:	movsxd rdi,DWORD PTR [rax+rdi*4]
  4a88b0:	movzx  eax,WORD PTR [r12+rbx*2]
  4a88b5:	add    rax,r11
  4a88b8:	movsxd r8,DWORD PTR [rax+r8*4]
  4a88bc:	mov    eax,esi
  4a88be:	or     eax,edx
  4a88c0:	or     eax,edi
  4a88c2:	or     eax,r8d
  4a88c5:	jns    4a8850 
  4a88c7:	test   edx,edx
  4a88c9:	mov    rbx,QWORD PTR [rsp+0x128]
  4a88d1:	js     4a88e9 
  4a88d3:	test   esi,esi
  4a88d5:	js     4a8929 
  4a88d7:	mov    eax,edx
  4a88d9:	shr    eax,0x1f
  4a88dc:	test   edi,edi
  4a88de:	jns    4a8971 
  4a88e4:	jmp    4a89fd 
  4a88e9:	mov    rcx,QWORD PTR [rsp]
  4a88ed:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a88f2:	jae    4a90ff 
  4a88f8:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a88fd:	jae    4a90e9 
  4a8903:	mov    rax,QWORD PTR [rsp+0x18]
  4a8908:	mov    BYTE PTR [rax+rcx*1],0x1
  4a890c:	mov    eax,0x1
  4a8911:	mov    QWORD PTR [rsp+0x28],rax
  4a8916:	xor    r14d,r14d
  4a8919:	mov    QWORD PTR [rsp+0xa0],0x0
  4a8925:	test   esi,esi
  4a8927:	jns    4a88d7 
  4a8929:	cmp    rbx,QWORD PTR [rsp+0x10]
  4a892e:	jae    4a90cb 
  4a8934:	cmp    rbx,QWORD PTR [rsp+0x8]
  4a8939:	jae    4a90e5 
  4a893f:	mov    rax,QWORD PTR [rsp+0x18]
  4a8944:	mov    BYTE PTR [rax+rbx*1],0x1
  4a8948:	mov    al,0x1
  4a894a:	mov    ecx,0x1
  4a894f:	mov    QWORD PTR [rsp+0x30],rcx
  4a8954:	mov    QWORD PTR [rsp+0x38],0x0
  4a895d:	mov    QWORD PTR [rsp+0x120],0x0
  4a8969:	test   edi,edi
  4a896b:	js     4a89fd 
  4a8971:	test   r8d,r8d
  4a8974:	js     4a8a7b 
  4a897a:	test   al,al
  4a897c:	je     4a8850 
  4a8982:	mov    r10,QWORD PTR [rsp+0x20]
  4a8987:	mov    r11,QWORD PTR [rsp+0x80]
  4a898f:	mov    r9,QWORD PTR [rsp+0x38]
  4a8994:	mov    r13,QWORD PTR [rsp+0x30]
  4a8999:	jmp    4a8a60 
  4a899e:	xchg   ax,ax
  4a89a0:	mov    QWORD PTR [rsp+0x28],r9
  4a89a5:	xor    r15d,r15d
  4a89a8:	mov    r9,rcx
  4a89ab:	test   r14,r14
  4a89ae:	jne    4a8dad 
  4a89b4:	jmp    4a8dcb 
  4a89b9:	nop    DWORD PTR [rax+0x0]
  4a89c0:	mov    rax,QWORD PTR [rsp+0x28]
  4a89c5:	mov    QWORD PTR [rsp+0x40],rax
  4a89ca:	mov    QWORD PTR [rsp+0x48],r14
  4a89cf:	mov    r13,QWORD PTR [rsp+0x30]
  4a89d4:	mov    QWORD PTR [rsp+0x50],r13
  4a89d9:	mov    r9,QWORD PTR [rsp+0x38]
  4a89de:	mov    QWORD PTR [rsp+0x58],r9
  4a89e3:	mov    r15,QWORD PTR [rsp+0x148]
  4a89eb:	mov    r10,QWORD PTR [rsp+0x20]
  4a89f0:	mov    r11,QWORD PTR [rsp+0x80]
  4a89f8:	jmp    4a8aec 
  4a89fd:	mov    rcx,QWORD PTR [rsp+0x110]
  4a8a05:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8a0a:	jae    4a919a 
  4a8a10:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8a15:	mov    r11,QWORD PTR [rsp+0x80]
  4a8a1d:	mov    r9,QWORD PTR [rsp+0x38]
  4a8a22:	mov    r13,QWORD PTR [rsp+0x30]
  4a8a27:	jae    4a9139 
  4a8a2d:	mov    rax,QWORD PTR [rsp+0x18]
  4a8a32:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8a36:	mov    QWORD PTR [rsp+0x60],0x1
  4a8a3f:	mov    QWORD PTR [rsp+0x68],0x0
  4a8a48:	mov    eax,0x1
  4a8a4d:	mov    QWORD PTR [rsp+0x88],rax
  4a8a55:	mov    r10d,0x0
  4a8a5b:	test   r8d,r8d
  4a8a5e:	js     4a8a8a 
  4a8a60:	mov    rax,QWORD PTR [rsp+0x28]
  4a8a65:	mov    QWORD PTR [rsp+0x40],rax
  4a8a6a:	mov    QWORD PTR [rsp+0x48],r14
  4a8a6f:	mov    QWORD PTR [rsp+0x50],r13
  4a8a74:	mov    QWORD PTR [rsp+0x58],r9
  4a8a79:	jmp    4a8aec 
  4a8a7b:	mov    r10,QWORD PTR [rsp+0x20]
  4a8a80:	mov    r9,QWORD PTR [rsp+0x38]
  4a8a85:	mov    r13,QWORD PTR [rsp+0x30]
  4a8a8a:	mov    rax,QWORD PTR [rsp+0x28]
  4a8a8f:	mov    QWORD PTR [rsp+0x40],rax
  4a8a94:	mov    QWORD PTR [rsp+0x48],r14
  4a8a99:	mov    QWORD PTR [rsp+0x50],r13
  4a8a9e:	mov    QWORD PTR [rsp+0x58],r9
  4a8aa3:	mov    rax,QWORD PTR [rsp+0x108]
  4a8aab:	cmp    rax,QWORD PTR [rsp+0x10]
  4a8ab0:	jae    4a9166 
  4a8ab6:	cmp    rax,QWORD PTR [rsp+0x8]
  4a8abb:	jae    4a9180 
  4a8ac1:	mov    rcx,QWORD PTR [rsp+0x18]
  4a8ac6:	mov    BYTE PTR [rcx+rax*1],0x1
  4a8aca:	mov    QWORD PTR [rsp+0x70],0x1
  4a8ad3:	mov    QWORD PTR [rsp+0x78],0x0
  4a8adc:	mov    eax,0x1
  4a8ae1:	mov    QWORD PTR [rsp+0x90],rax
  4a8ae9:	xor    r11d,r11d
  4a8aec:	mov    QWORD PTR [rsp+0xb8],rdx
  4a8af4:	mov    QWORD PTR [rsp+0xc8],rsi
  4a8afc:	mov    QWORD PTR [rsp+0xd8],rdi
  4a8b04:	mov    QWORD PTR [rsp+0xe8],r8
  4a8b0c:	cmp    r15,0x100
  4a8b13:	mov    rbp,QWORD PTR [rsp+0x150]
  4a8b1b:	jne    4a8da0 
  4a8b21:	mov    rbx,QWORD PTR [r12+0x2b0]
  4a8b29:	add    rbx,QWORD PTR [r12+0x270]
  4a8b31:	mov    r15d,0x100
  4a8b37:	cmp    rbx,0x20
  4a8b3b:	mov    rcx,QWORD PTR [rsp+0xa0]
  4a8b43:	ja     4a8e47 
  4a8b49:	shl    rbx,0x6
  4a8b4d:	cmp    rbx,0x201
  4a8b54:	mov    eax,0x200
  4a8b59:	cmovb  rbx,rax
  4a8b5d:	cmp    rcx,rbx
  4a8b60:	mov    rax,QWORD PTR [rsp+0x120]
  4a8b68:	mov    QWORD PTR [rsp+0x80],r11
  4a8b70:	mov    QWORD PTR [rsp+0x20],rbx
  4a8b75:	jb     4a8c02 
  4a8b7b:	mov    QWORD PTR [rsp+0x30],r13
  4a8b80:	mov    r13,r10
  4a8b83:	lea    rdi,[rsp+0x130]
  4a8b8b:	mov    rsi,r12
  4a8b8e:	mov    rdx,QWORD PTR [rsp+0x28]
  4a8b93:	mov    rbx,r9
  4a8b96:	call   5e7830 
  4a8b9b:	mov    r9,rbx
  4a8b9e:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8ba6:	jne    4a8bcb 
  4a8ba8:	mov    rcx,QWORD PTR [rsp]
  4a8bac:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8bb1:	jae    4a91e2 
  4a8bb7:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8bbc:	jae    4a90e9 
  4a8bc2:	mov    rax,QWORD PTR [rsp+0x18]
  4a8bc7:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8bcb:	mov    QWORD PTR [rsp+0x40],0x1
  4a8bd4:	mov    QWORD PTR [rsp+0x48],0x0
  4a8bdd:	mov    eax,0x1
  4a8be2:	mov    QWORD PTR [rsp+0x28],rax
  4a8be7:	xor    r14d,r14d
  4a8bea:	mov    rax,r9
  4a8bed:	mov    r10,r13
  4a8bf0:	mov    r11,QWORD PTR [rsp+0x80]
  4a8bf8:	mov    r13,QWORD PTR [rsp+0x30]
  4a8bfd:	mov    rbx,QWORD PTR [rsp+0x20]
  4a8c02:	cmp    rax,rbx
  4a8c05:	jb     4a8c77 
  4a8c07:	lea    rdi,[rsp+0x130]
  4a8c0f:	mov    rsi,r12
  4a8c12:	mov    rdx,r13
  4a8c15:	mov    rcx,rax
  4a8c18:	mov    r13,r10
  4a8c1b:	call   5e7830 
  4a8c20:	mov    r10,r13
  4a8c23:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8c2b:	jne    4a8c54 
  4a8c2d:	mov    rcx,QWORD PTR [rsp+0x128]
  4a8c35:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8c3a:	jae    4a91c4 
  4a8c40:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8c45:	jae    4a9139 
  4a8c4b:	mov    rax,QWORD PTR [rsp+0x18]
  4a8c50:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8c54:	mov    QWORD PTR [rsp+0x50],0x1
  4a8c5d:	mov    QWORD PTR [rsp+0x58],0x0
  4a8c66:	mov    r13d,0x1
  4a8c6c:	xor    r9d,r9d
  4a8c6f:	mov    r11,QWORD PTR [rsp+0x80]
  4a8c77:	cmp    r10,rbx
  4a8c7a:	jb     4a8d03 
  4a8c80:	mov    QWORD PTR [rsp+0x38],r9
  4a8c85:	lea    rdi,[rsp+0x130]
  4a8c8d:	mov    rsi,r12
  4a8c90:	mov    rdx,QWORD PTR [rsp+0x88]
  4a8c98:	mov    rcx,r10
  4a8c9b:	mov    rbx,r11
  4a8c9e:	call   5e7830 
  4a8ca3:	mov    r11,rbx
  4a8ca6:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8cae:	jne    4a8cd7 
  4a8cb0:	mov    rcx,QWORD PTR [rsp+0x110]
  4a8cb8:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8cbd:	jae    4a91de 
  4a8cc3:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8cc8:	jae    4a9139 
  4a8cce:	mov    rax,QWORD PTR [rsp+0x18]
  4a8cd3:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8cd7:	mov    QWORD PTR [rsp+0x60],0x1
  4a8ce0:	mov    QWORD PTR [rsp+0x68],0x0
  4a8ce9:	mov    eax,0x1
  4a8cee:	mov    QWORD PTR [rsp+0x88],rax
  4a8cf6:	xor    r10d,r10d
  4a8cf9:	mov    r9,QWORD PTR [rsp+0x38]
  4a8cfe:	mov    rbx,QWORD PTR [rsp+0x20]
  4a8d03:	cmp    r11,rbx
  4a8d06:	jb     4a8da8 
  4a8d0c:	mov    QWORD PTR [rsp+0x20],r10
  4a8d11:	mov    rax,QWORD PTR [rsp+0x108]
  4a8d19:	mov    QWORD PTR [rsp],rax
  4a8d1d:	lea    rdi,[rsp+0x130]
  4a8d25:	mov    rsi,r12
  4a8d28:	mov    rdx,QWORD PTR [rsp+0x90]
  4a8d30:	mov    rcx,r11
  4a8d33:	mov    rbx,r9
  4a8d36:	call   5e7830 
  4a8d3b:	mov    r9,rbx
  4a8d3e:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8d46:	jne    4a8d6b 
  4a8d48:	mov    rcx,QWORD PTR [rsp]
  4a8d4c:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8d51:	jae    4a91e2 
  4a8d57:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8d5c:	jae    4a90e9 
  4a8d62:	mov    rax,QWORD PTR [rsp+0x18]
  4a8d67:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8d6b:	mov    QWORD PTR [rsp+0x70],0x1
  4a8d74:	mov    QWORD PTR [rsp+0x78],0x0
  4a8d7d:	mov    eax,0x1
  4a8d82:	mov    QWORD PTR [rsp+0x90],rax
  4a8d8a:	xor    r11d,r11d
  4a8d8d:	mov    r10,QWORD PTR [rsp+0x20]
  4a8d92:	test   r14,r14
  4a8d95:	jne    4a8dad 
  4a8d97:	jmp    4a8dcb 
  4a8d99:	nop    DWORD PTR [rax+0x0]
  4a8da0:	mov    r14,QWORD PTR [rsp+0xa0]
  4a8da8:	test   r14,r14
  4a8dab:	je     4a8dcb 
  4a8dad:	mov    rax,r14
  4a8db0:	sub    rax,r15
  4a8db3:	jb     4a90b5 
  4a8db9:	mov    rcx,QWORD PTR [rsp+0x28]
  4a8dbe:	add    rcx,r15
  4a8dc1:	mov    QWORD PTR [rsp+0x40],rcx
  4a8dc6:	mov    QWORD PTR [rsp+0x48],rax
  4a8dcb:	test   r9,r9
  4a8dce:	je     4a8dec 
  4a8dd0:	mov    rax,r9
  4a8dd3:	mov    r14,r9
  4a8dd6:	sub    rax,r15
  4a8dd9:	jb     4a90b5 
  4a8ddf:	add    r13,r15
  4a8de2:	mov    QWORD PTR [rsp+0x50],r13
  4a8de7:	mov    QWORD PTR [rsp+0x58],rax
  4a8dec:	test   r10,r10
  4a8def:	je     4a8e15 
  4a8df1:	mov    rax,r10
  4a8df4:	mov    r14,r10
  4a8df7:	sub    rax,r15
  4a8dfa:	jb     4a90b5 
  4a8e00:	mov    rcx,QWORD PTR [rsp+0x88]
  4a8e08:	add    rcx,r15
  4a8e0b:	mov    QWORD PTR [rsp+0x60],rcx
  4a8e10:	mov    QWORD PTR [rsp+0x68],rax
  4a8e15:	test   r11,r11
  4a8e18:	je     4a83f6 
  4a8e1e:	mov    rax,r11
  4a8e21:	mov    r14,r11
  4a8e24:	sub    rax,r15
  4a8e27:	jb     4a90b5 
  4a8e2d:	mov    rcx,QWORD PTR [rsp+0x90]
  4a8e35:	add    rcx,r15
  4a8e38:	mov    QWORD PTR [rsp+0x70],rcx
  4a8e3d:	mov    QWORD PTR [rsp+0x78],rax
  4a8e42:	jmp    4a83f6 
  4a8e47:	mov    r14,rcx
  4a8e4a:	test   r14,r14
  4a8e4d:	jne    4a8dad 
  4a8e53:	jmp    4a8dcb 
  4a8e58:	lea    rsi,[rsp+0xb0]
  4a8e60:	lea    rdx,[rsp+0x40]
  4a8e65:	mov    rdi,r12
  4a8e68:	call   60f290 
  4a8e6d:	mov    r8,QWORD PTR [rsp+0xc0]
  4a8e75:	mov    r9,QWORD PTR [rsp+0xc8]
  4a8e7d:	mov    rdx,QWORD PTR [rsp+0xd0]
  4a8e85:	mov    rsi,QWORD PTR [rsp+0xd8]
  4a8e8d:	mov    rax,QWORD PTR [rsp+0xe0]
  4a8e95:	mov    rcx,QWORD PTR [rsp+0xe8]
  4a8e9d:	mov    rdi,QWORD PTR [rsp+0x48]
  4a8ea2:	test   rdi,rdi
  4a8ea5:	je     4a8f28 
  4a8eab:	mov    r10,QWORD PTR [rsp+0xb0]
  4a8eb3:	mov    r11,QWORD PTR [rsp+0x40]
  4a8eb8:	mov    rbx,QWORD PTR [rsp+0xb8]
  4a8ec0:	mov    r14,QWORD PTR [r10+0x210]
  4a8ec7:	mov    r15d,DWORD PTR [r10+0x218]
  4a8ece:	sub    r14,r15
  4a8ed1:	shl    r14,0x2
  4a8ed5:	add    r14,QWORD PTR [r10+0x208]
  4a8edc:	xor    r15d,r15d
  4a8edf:	nop
  4a8ee0:	movzx  r12d,BYTE PTR [r11+r15*1]
  4a8ee5:	movzx  r12d,WORD PTR [r10+r12*2]
  4a8eea:	add    r12,r14
  4a8eed:	movsxd rbx,DWORD PTR [r12+rbx*4]
  4a8ef1:	test   rbx,rbx
  4a8ef4:	js     4a8f00 
  4a8ef6:	inc    r15
  4a8ef9:	cmp    rdi,r15
  4a8efc:	jne    4a8ee0 
  4a8efe:	jmp    4a8f28 
  4a8f00:	mov    rdi,QWORD PTR [rsp+0xf0]
  4a8f08:	cmp    rdi,QWORD PTR [rsp+0x10]
  4a8f0d:	jae    4a9115 
  4a8f13:	cmp    rdi,QWORD PTR [rsp+0x8]
  4a8f18:	jae    4a9127 
  4a8f1e:	mov    r10,QWORD PTR [rsp+0x18]
  4a8f23:	mov    BYTE PTR [r10+rdi*1],0x1
  4a8f28:	mov    rdi,QWORD PTR [rsp+0x58]
  4a8f2d:	test   rdi,rdi
  4a8f30:	mov    r15,QWORD PTR [rsp+0x8]
  4a8f35:	mov    r12,QWORD PTR [rsp+0x10]
  4a8f3a:	je     4a8f7e 
  4a8f3c:	mov    r10,QWORD PTR [rsp+0x50]
  4a8f41:	mov    r11,QWORD PTR [r8+0x210]
  4a8f48:	mov    ebx,DWORD PTR [r8+0x218]
  4a8f4f:	sub    r11,rbx
  4a8f52:	shl    r11,0x2
  4a8f56:	add    r11,QWORD PTR [r8+0x208]
  4a8f5d:	xor    ebx,ebx
  4a8f5f:	nop
  4a8f60:	movzx  r14d,BYTE PTR [r10+rbx*1]
  4a8f65:	movzx  r14d,WORD PTR [r8+r14*2]
  4a8f6a:	add    r14,r11
  4a8f6d:	movsxd r9,DWORD PTR [r14+r9*4]
  4a8f71:	test   r9,r9
  4a8f74:	js     4a8f8a 
  4a8f76:	inc    rbx
  4a8f79:	cmp    rdi,rbx
  4a8f7c:	jne    4a8f60 
  4a8f7e:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8f83:	test   rdi,rdi
  4a8f86:	jne    4a8fb8 
  4a8f88:	jmp    4a8ffe 
  4a8f8a:	mov    rdi,QWORD PTR [rsp+0xf8]
  4a8f92:	cmp    rdi,r12
  4a8f95:	jae    4a9115 
  4a8f9b:	cmp    rdi,r15
  4a8f9e:	jae    4a9127 
  4a8fa4:	mov    r8,QWORD PTR [rsp+0x18]
  4a8fa9:	mov    BYTE PTR [r8+rdi*1],0x1
  4a8fae:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8fb3:	test   rdi,rdi
  4a8fb6:	je     4a8ffe 
  4a8fb8:	mov    r8,QWORD PTR [rsp+0x60]
  4a8fbd:	mov    r9,QWORD PTR [rdx+0x210]
  4a8fc4:	mov    r10d,DWORD PTR [rdx+0x218]
  4a8fcb:	sub    r9,r10
  4a8fce:	shl    r9,0x2
  4a8fd2:	add    r9,QWORD PTR [rdx+0x208]
  4a8fd9:	xor    r10d,r10d
  4a8fdc:	nop    DWORD PTR [rax+0x0]
  4a8fe0:	movzx  r11d,BYTE PTR [r8+r10*1]
  4a8fe5:	movzx  r11d,WORD PTR [rdx+r11*2]
  4a8fea:	add    r11,r9
  4a8fed:	movsxd rsi,DWORD PTR [r11+rsi*4]
  4a8ff1:	test   rsi,rsi
  4a8ff4:	js     4a900d 
  4a8ff6:	inc    r10
  4a8ff9:	cmp    rdi,r10
  4a8ffc:	jne    4a8fe0 
  4a8ffe:	mov    rdx,QWORD PTR [rsp+0x78]
  4a9003:	test   rdx,rdx
  4a9006:	jne    4a903a 
  4a9008:	jmp    4a90a3 
  4a900d:	mov    rdi,QWORD PTR [rsp+0x100]
  4a9015:	cmp    rdi,r12
  4a9018:	jae    4a9115 
  4a901e:	cmp    rdi,r15
  4a9021:	jae    4a9127 
  4a9027:	mov    rdx,QWORD PTR [rsp+0x18]
  4a902c:	mov    BYTE PTR [rdx+rdi*1],0x1
  4a9030:	mov    rdx,QWORD PTR [rsp+0x78]
  4a9035:	test   rdx,rdx
  4a9038:	je     4a90a3 
  4a903a:	mov    rsi,QWORD PTR [rsp+0x70]
  4a903f:	mov    rdi,QWORD PTR [rax+0x210]
  4a9046:	mov    r8d,DWORD PTR [rax+0x218]
  4a904d:	sub    rdi,r8
  4a9050:	shl    rdi,0x2
  4a9054:	add    rdi,QWORD PTR [rax+0x208]
  4a905b:	xor    r8d,r8d
  4a905e:	xchg   ax,ax
  4a9060:	movzx  r9d,BYTE PTR [rsi+r8*1]
  4a9065:	movzx  r9d,WORD PTR [rax+r9*2]
  4a906a:	add    r9,rdi
  4a906d:	movsxd rcx,DWORD PTR [r9+rcx*4]
  4a9071:	test   rcx,rcx
  4a9074:	js     4a9080 
  4a9076:	inc    r8
  4a9079:	cmp    rdx,r8
  4a907c:	jne    4a9060 
  4a907e:	jmp    4a90a3 
  4a9080:	mov    rdi,QWORD PTR [rsp+0x108]
  4a9088:	cmp    rdi,r12
  4a908b:	jae    4a9115 
  4a9091:	cmp    rdi,r15
  4a9094:	jae    4a9127 
  4a909a:	mov    rax,QWORD PTR [rsp+0x18]
  4a909f:	mov    BYTE PTR [rax+rdi*1],0x1
  4a90a3:	add    rsp,0x158
  4a90aa:	pop    rbx
  4a90ab:	pop    r12
  4a90ad:	pop    r13
  4a90af:	pop    r14
  4a90b1:	pop    r15
  4a90b3:	pop    rbp
  4a90b4:	ret
  4a90b5:	lea    rcx,[rip+0x1ed874]        # 696930 
  4a90bc:	mov    rdi,r15
  4a90bf:	mov    rsi,r14
  4a90c2:	mov    rdx,r14
  4a90c5:	call   QWORD PTR [rip+0x1f6bb5]        # 69fc80 
  4a90cb:	mov    QWORD PTR [rsp],rbx
  4a90cf:	lea    rdx,[rip+0x1efb72]        # 698c48 
  4a90d6:	mov    rdi,QWORD PTR [rsp]
  4a90da:	mov    rsi,QWORD PTR [rsp+0x10]
  4a90df:	call   QWORD PTR [rip+0x1f6b63]        # 69fc48 
  4a90e5:	mov    QWORD PTR [rsp],rbx
  4a90e9:	lea    rdx,[rip+0x1f0650]        # 699740 
  4a90f0:	mov    rdi,QWORD PTR [rsp]
  4a90f4:	mov    rsi,QWORD PTR [rsp+0x8]
  4a90f9:	call   QWORD PTR [rip+0x1f6b49]        # 69fc48 
  4a90ff:	lea    rdx,[rip+0x1efb42]        # 698c48 
  4a9106:	mov    rdi,QWORD PTR [rsp]
  4a910a:	mov    rsi,QWORD PTR [rsp+0x10]
  4a910f:	call   QWORD PTR [rip+0x1f6b33]        # 69fc48 
  4a9115:	lea    rdx,[rip+0x1efb2c]        # 698c48 
  4a911c:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9121:	call   QWORD PTR [rip+0x1f6b21]        # 69fc48 
  4a9127:	lea    rdx,[rip+0x1f0612]        # 699740 
  4a912e:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9133:	call   QWORD PTR [rip+0x1f6b0f]        # 69fc48 
  4a9139:	mov    QWORD PTR [rsp],rcx
  4a913d:	lea    rdx,[rip+0x1f05fc]        # 699740 
  4a9144:	mov    rdi,QWORD PTR [rsp]
  4a9148:	mov    rsi,QWORD PTR [rsp+0x8]
  4a914d:	call   QWORD PTR [rip+0x1f6af5]        # 69fc48 
  4a9153:	lea    r8,[rip+0x1f2cb6]        # 69be10 
  4a915a:	mov    rsi,rcx
  4a915d:	mov    rdx,rax
  4a9160:	call   QWORD PTR [rip+0x1f6c7a]        # 69fde0 
  4a9166:	mov    QWORD PTR [rsp],rax
  4a916a:	lea    rdx,[rip+0x1efad7]        # 698c48 
  4a9171:	mov    rdi,QWORD PTR [rsp]
  4a9175:	mov    rsi,QWORD PTR [rsp+0x10]
  4a917a:	call   QWORD PTR [rip+0x1f6ac8]        # 69fc48 
  4a9180:	mov    QWORD PTR [rsp],rax
  4a9184:	lea    rdx,[rip+0x1f05b5]        # 699740 
  4a918b:	mov    rdi,QWORD PTR [rsp]
  4a918f:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9194:	call   QWORD PTR [rip+0x1f6aae]        # 69fc48 
  4a919a:	mov    QWORD PTR [rsp],rcx
  4a919e:	lea    rdx,[rip+0x1efaa3]        # 698c48 
  4a91a5:	mov    rdi,QWORD PTR [rsp]
  4a91a9:	mov    rsi,QWORD PTR [rsp+0x10]
  4a91ae:	call   QWORD PTR [rip+0x1f6a94]        # 69fc48 
  4a91b4:	lea    r8,[rip+0x1f2c6d]        # 69be28 
  4a91bb:	mov    rsi,rcx
  4a91be:	call   QWORD PTR [rip+0x1f6c1c]        # 69fde0 
  4a91c4:	mov    QWORD PTR [rsp],rcx
  4a91c8:	lea    rdx,[rip+0x1ed749]        # 696918 
  4a91cf:	mov    rdi,QWORD PTR [rsp]
  4a91d3:	mov    rsi,QWORD PTR [rsp+0x10]
  4a91d8:	call   QWORD PTR [rip+0x1f6a6a]        # 69fc48 
  4a91de:	mov    QWORD PTR [rsp],rcx
  4a91e2:	lea    rdx,[rip+0x1ed72f]        # 696918 
  4a91e9:	mov    rdi,QWORD PTR [rsp]
  4a91ed:	mov    rsi,QWORD PTR [rsp+0x10]
  4a91f2:	call   QWORD PTR [rip+0x1f6a50]        # 69fc48 
