
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

00000000004a81c0 :
  4a81c0:	push   rbp
  4a81c1:	push   r15
  4a81c3:	push   r14
  4a81c5:	push   r13
  4a81c7:	push   r12
  4a81c9:	push   rbx
  4a81ca:	sub    rsp,0x158
  4a81d1:	mov    QWORD PTR [rsp+0x8],r9
  4a81d6:	mov    QWORD PTR [rsp+0x18],r8
  4a81db:	mov    rbp,rdx
  4a81de:	mov    DWORD PTR [rsp+0xac],esi
  4a81e5:	mov    r12,rdi
  4a81e8:	mov    QWORD PTR [rsp+0xb0],rdi
  4a81f0:	mov    DWORD PTR [rsp+0xb8],0x0
  4a81fb:	mov    QWORD PTR [rsp+0xc0],rdi
  4a8203:	mov    DWORD PTR [rsp+0xc8],0x0
  4a820e:	mov    QWORD PTR [rsp+0xd0],rdi
  4a8216:	mov    DWORD PTR [rsp+0xd8],0x0
  4a8221:	mov    QWORD PTR [rsp+0xe0],rdi
  4a8229:	mov    DWORD PTR [rsp+0xe8],0x0
  4a8234:	pxor   xmm0,xmm0
  4a8238:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4a8241:	movdqa XMMWORD PTR [rsp+0xf0],xmm0
  4a824a:	mov    QWORD PTR [rsp+0x40],0x1
  4a8253:	mov    QWORD PTR [rsp+0x48],0x0
  4a825c:	mov    QWORD PTR [rsp+0x50],0x1
  4a8265:	mov    QWORD PTR [rsp+0x58],0x0
  4a826e:	mov    QWORD PTR [rsp+0x60],0x1
  4a8277:	mov    QWORD PTR [rsp+0x68],0x0
  4a8280:	mov    QWORD PTR [rsp+0x70],0x1
  4a8289:	mov    QWORD PTR [rsp+0x78],0x0
  4a8292:	mov    QWORD PTR [rsp+0x10],rcx
  4a8297:	shl    rcx,0x4
  4a829b:	add    rcx,rdx
  4a829e:	mov    QWORD PTR [rsp+0x118],rcx
  4a82a6:	mov    QWORD PTR [rsp+0xa0],0x0
  4a82b2:	test   BYTE PTR [rsp+0xac],0x1
  4a82ba:	je     4a84f0 
  4a82c0:	mov    eax,0x4
  4a82c5:	xor    esi,esi
  4a82c7:	mov    r14,QWORD PTR [rsp+0x118]
  4a82cf:	movabs r15,0x8080808080808080
  4a82d9:	mov    r13,QWORD PTR [rsp+0xa0]
  4a82e1:	lea    r8,[rsi*8+0x4]
  4a82e9:	inc    rsi
  4a82ec:	neg    rax
  4a82ef:	nop
  4a82f0:	cmp    QWORD PTR [rsp+r8*2+0x40],0x0
  4a82f6:	je     4a8323 
  4a82f8:	add    r8,0x8
  4a82fc:	lea    rcx,[rax+rsi*1]
  4a8300:	inc    rcx
  4a8303:	inc    rsi
  4a8306:	cmp    rcx,0x1
  4a830a:	jne    4a82f0 
  4a830c:	jmp    4a85d0 
  4a8311:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8320:	inc    r13
  4a8323:	cmp    rbp,r14
  4a8326:	je     4a8cf7 
  4a832c:	mov    rax,rbp
  4a832f:	add    rbp,0x10
  4a8333:	mov    rcx,QWORD PTR [rax+0x8]
  4a8337:	test   rcx,rcx
  4a833a:	je     4a8320 
  4a833c:	mov    rdi,QWORD PTR [rax]
  4a833f:	cmp    BYTE PTR [rdi],0x0
  4a8342:	js     4a84eb 
  4a8348:	mov    rdx,rcx
  4a834b:	and    rdx,0xffffffffffffffc0
  4a834f:	lea    r9,[rdi+rdx*1]
  4a8353:	test   rdx,rdx
  4a8356:	je     4a83a2 
  4a8358:	xor    eax,eax
  4a835a:	nop    WORD PTR [rax+rax*1+0x0]
  4a8360:	lea    r10,[rdi+rax*1]
  4a8364:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4a8369:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4a836f:	por    xmm1,xmm0
  4a8373:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4a8379:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4a837f:	por    xmm2,xmm0
  4a8383:	por    xmm2,xmm1
  4a8387:	pmovmskb r11d,xmm2
  4a838c:	test   r11d,r11d
  4a838f:	jne    4a8490 
  4a8395:	add    rax,0x40
  4a8399:	add    r10,0x40
  4a839d:	cmp    r10,r9
  4a83a0:	jne    4a8360 
  4a83a2:	mov    rax,rcx
  4a83a5:	movabs r10,0x7fffffffffffffc0
  4a83af:	and    rax,r10
  4a83b2:	add    rax,rdi
  4a83b5:	mov    r10,rcx
  4a83b8:	and    r10,0x38
  4a83bc:	je     4a83e3 
  4a83be:	xor    r11d,r11d
  4a83c1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a83d0:	test   QWORD PTR [rax+r11*1],r15
  4a83d4:	jne    4a8467 
  4a83da:	add    r11,0x8
  4a83de:	cmp    r10,r11
  4a83e1:	jne    4a83d0 
  4a83e3:	mov    r11d,ecx
  4a83e6:	and    r11d,0x7
  4a83ea:	je     4a8320 
  4a83f0:	cmp    BYTE PTR [rax+r10*1],0x0
  4a83f5:	js     4a8467 
  4a83f7:	cmp    r11d,0x1
  4a83fb:	je     4a8320 
  4a8401:	cmp    BYTE PTR [rax+r10*1+0x1],0x0
  4a8407:	js     4a8467 
  4a8409:	cmp    r11d,0x2
  4a840d:	je     4a8320 
  4a8413:	cmp    BYTE PTR [rax+r10*1+0x2],0x0
  4a8419:	js     4a8467 
  4a841b:	cmp    r11d,0x3
  4a841f:	je     4a8320 
  4a8425:	cmp    BYTE PTR [rax+r10*1+0x3],0x0
  4a842b:	js     4a8467 
  4a842d:	cmp    r11d,0x4
  4a8431:	je     4a8320 
  4a8437:	cmp    BYTE PTR [rax+r10*1+0x4],0x0
  4a843d:	js     4a8467 
  4a843f:	cmp    r11d,0x5
  4a8443:	je     4a8320 
  4a8449:	cmp    BYTE PTR [rax+r10*1+0x5],0x0
  4a844f:	js     4a8467 
  4a8451:	cmp    r11d,0x6
  4a8455:	je     4a8320 
  4a845b:	cmp    BYTE PTR [rax+r10*1+0x6],0x0
  4a8461:	jns    4a8320 
  4a8467:	test   rdx,rdx
  4a846a:	je     4a847b 
  4a846c:	cmp    rdx,rcx
  4a846f:	je     4a847b 
  4a8471:	cmp    BYTE PTR [r9],0xc0
  4a8475:	jl     4a9066 
  4a847b:	and    ecx,0x3f
  4a847e:	mov    r10,r9
  4a8481:	jmp    4a84ae 
  4a8483:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8490:	test   rax,rax
  4a8493:	je     4a84ab 
  4a8495:	cmp    rcx,rax
  4a8498:	jbe    4a84a5 
  4a849a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4a849e:	jge    4a84ab 
  4a84a0:	jmp    4a9005 
  4a84a5:	jne    4a9005 
  4a84ab:	sub    rcx,rax
  4a84ae:	mov    DWORD PTR [rsp+r8*2+0xb0],0x0
  4a84ba:	mov    QWORD PTR [rsp+rsi*8+0xe8],r13
  4a84c2:	inc    r13
  4a84c5:	mov    QWORD PTR [rsp+r8*2+0x38],r10
  4a84ca:	mov    QWORD PTR [rsp+r8*2+0x40],rcx
  4a84cf:	cmp    rsi,0x5
  4a84d3:	mov    eax,0x4
  4a84d8:	cmovae rax,rsi
  4a84dc:	cmp    rsi,0x3
  4a84e0:	jbe    4a82e1 
  4a84e6:	jmp    4a85d0 
  4a84eb:	mov    r10,rdi
  4a84ee:	jmp    4a84ae 
  4a84f0:	mov    edx,0x4
  4a84f5:	xor    eax,eax
  4a84f7:	mov    r9,QWORD PTR [rsp+0x118]
  4a84ff:	mov    r13,QWORD PTR [rsp+0xa0]
  4a8507:	lea    rcx,[rax*8+0x4]
  4a850f:	inc    rax
  4a8512:	neg    rdx
  4a8515:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8520:	cmp    QWORD PTR [rsp+rcx*2+0x40],0x0
  4a8526:	je     4a8550 
  4a8528:	add    rcx,0x8
  4a852c:	lea    rsi,[rdx+rax*1]
  4a8530:	inc    rsi
  4a8533:	inc    rax
  4a8536:	cmp    rsi,0x1
  4a853a:	jne    4a8520 
  4a853c:	jmp    4a85d0 
  4a8541:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8550:	cmp    rbp,r9
  4a8553:	je     4a8cf7 
  4a8559:	mov    rsi,r13
  4a855c:	mov    rdi,rbp
  4a855f:	nop
  4a8560:	mov    rdx,QWORD PTR [rdi+0x8]
  4a8564:	test   rdx,rdx
  4a8567:	jne    4a8580 
  4a8569:	add    rdi,0x10
  4a856d:	inc    rsi
  4a8570:	cmp    rdi,r9
  4a8573:	jne    4a8560 
  4a8575:	jmp    4a8cf7 
  4a857a:	nop    WORD PTR [rax+rax*1+0x0]
  4a8580:	mov    r8,QWORD PTR [rdi]
  4a8583:	lea    r13,[rsi+0x1]
  4a8587:	mov    DWORD PTR [rsp+rcx*2+0xb0],0x0
  4a8592:	mov    QWORD PTR [rsp+rax*8+0xe8],rsi
  4a859a:	mov    QWORD PTR [rsp+rcx*2+0x38],r8
  4a859f:	mov    QWORD PTR [rsp+rcx*2+0x40],rdx
  4a85a4:	cmp    rax,0x5
  4a85a8:	mov    edx,0x4
  4a85ad:	cmovae rdx,rax
  4a85b1:	lea    rbp,[rdi+0x10]
  4a85b5:	cmp    rax,0x3
  4a85b9:	jbe    4a8507 
  4a85bf:	inc    rsi
  4a85c2:	add    rdi,0x10
  4a85c6:	mov    r13,rsi
  4a85c9:	mov    rbp,rdi
  4a85cc:	nop    DWORD PTR [rax+0x0]
  4a85d0:	mov    QWORD PTR [rsp+0xa0],r13
  4a85d8:	mov    r9,QWORD PTR [rsp+0x40]
  4a85dd:	mov    r14,QWORD PTR [rsp+0x48]
  4a85e2:	mov    r13,QWORD PTR [rsp+0x50]
  4a85e7:	mov    rcx,QWORD PTR [rsp+0x58]
  4a85ec:	mov    rax,QWORD PTR [rsp+0x60]
  4a85f1:	mov    QWORD PTR [rsp+0x88],rax
  4a85f9:	mov    r10,QWORD PTR [rsp+0x68]
  4a85fe:	mov    rax,QWORD PTR [rsp+0x70]
  4a8603:	mov    QWORD PTR [rsp+0x90],rax
  4a860b:	cmp    r14,rcx
  4a860e:	mov    rax,rcx
  4a8611:	cmovb  rax,r14
  4a8615:	mov    r11,QWORD PTR [rsp+0x78]
  4a861a:	cmp    rax,r10
  4a861d:	cmovae rax,r10
  4a8621:	cmp    rax,r11
  4a8624:	cmovae rax,r11
  4a8628:	cmp    rax,0x100
  4a862e:	mov    ebx,0x100
  4a8633:	cmovb  rbx,rax
  4a8637:	test   rax,rax
  4a863a:	je     4a8860 
  4a8640:	mov    QWORD PTR [rsp+0x80],r11
  4a8648:	mov    QWORD PTR [rsp+0x20],r10
  4a864d:	mov    QWORD PTR [rsp+0x150],rbp
  4a8655:	mov    r11,QWORD PTR [r12+0x210]
  4a865d:	mov    eax,DWORD PTR [r12+0x218]
  4a8665:	sub    r11,rax
  4a8668:	shl    r11,0x2
  4a866c:	add    r11,QWORD PTR [r12+0x208]
  4a8674:	mov    eax,DWORD PTR [rsp+0xb8]
  4a867b:	mov    esi,DWORD PTR [rsp+0xc8]
  4a8682:	mov    edi,DWORD PTR [rsp+0xd8]
  4a8689:	mov    r8d,DWORD PTR [rsp+0xe8]
  4a8691:	mov    rdx,QWORD PTR [rsp+0xf0]
  4a8699:	mov    QWORD PTR [rsp],rdx
  4a869d:	mov    rdx,QWORD PTR [rsp+0xf8]
  4a86a5:	mov    QWORD PTR [rsp+0x128],rdx
  4a86ad:	mov    rdx,QWORD PTR [rsp+0x100]
  4a86b5:	mov    QWORD PTR [rsp+0x110],rdx
  4a86bd:	mov    QWORD PTR [rsp+0x148],rbx
  4a86c5:	mov    r10,rbx
  4a86c8:	neg    r10
  4a86cb:	mov    r15d,0x1
  4a86d1:	mov    QWORD PTR [rsp+0x30],r13
  4a86d6:	mov    QWORD PTR [rsp+0x28],r9
  4a86db:	mov    QWORD PTR [rsp+0x38],rcx
  4a86e0:	mov    QWORD PTR [rsp+0x120],rcx
  4a86e8:	mov    QWORD PTR [rsp+0x98],r14
  4a86f0:	jmp    4a8714 
  4a86f2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8700:	lea    rcx,[r10+r15*1]
  4a8704:	inc    rcx
  4a8707:	inc    r15
  4a870a:	cmp    rcx,0x1
  4a870e:	je     4a8870 
  4a8714:	movzx  edx,BYTE PTR [r9+r15*1-0x1]
  4a871a:	movzx  ecx,BYTE PTR [r13+r15*1-0x1]
  4a8720:	mov    rbx,QWORD PTR [rsp+0x88]
  4a8728:	movzx  ebp,BYTE PTR [rbx+r15*1-0x1]
  4a872e:	mov    rbx,QWORD PTR [rsp+0x90]
  4a8736:	movzx  ebx,BYTE PTR [rbx+r15*1-0x1]
  4a873c:	movzx  edx,WORD PTR [r12+rdx*2]
  4a8741:	cdqe
  4a8743:	add    rdx,r11
  4a8746:	mov    eax,DWORD PTR [rdx+rax*4]
  4a8749:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a874e:	movsxd rdx,esi
  4a8751:	add    rcx,r11
  4a8754:	mov    esi,DWORD PTR [rcx+rdx*4]
  4a8757:	movzx  ecx,WORD PTR [r12+rbp*2]
  4a875c:	movsxd rdx,edi
  4a875f:	add    rcx,r11
  4a8762:	mov    edi,DWORD PTR [rcx+rdx*4]
  4a8765:	movzx  ecx,WORD PTR [r12+rbx*2]
  4a876a:	movsxd rdx,r8d
  4a876d:	add    rcx,r11
  4a8770:	mov    r8d,DWORD PTR [rcx+rdx*4]
  4a8774:	mov    ecx,esi
  4a8776:	or     ecx,eax
  4a8778:	or     ecx,edi
  4a877a:	or     ecx,r8d
  4a877d:	jns    4a8700 
  4a877f:	test   eax,eax
  4a8781:	mov    rbx,QWORD PTR [rsp+0x128]
  4a8789:	js     4a87a1 
  4a878b:	test   esi,esi
  4a878d:	js     4a87e1 
  4a878f:	mov    edx,eax
  4a8791:	shr    edx,0x1f
  4a8794:	test   edi,edi
  4a8796:	jns    4a8829 
  4a879c:	jmp    4a88ad 
  4a87a1:	mov    rdx,QWORD PTR [rsp]
  4a87a5:	cmp    rdx,QWORD PTR [rsp+0x10]
  4a87aa:	jae    4a8fb1 
  4a87b0:	cmp    rdx,QWORD PTR [rsp+0x8]
  4a87b5:	jae    4a8f9b 
  4a87bb:	mov    rcx,QWORD PTR [rsp+0x18]
  4a87c0:	mov    BYTE PTR [rcx+rdx*1],0x1
  4a87c4:	mov    ecx,0x1
  4a87c9:	mov    QWORD PTR [rsp+0x28],rcx
  4a87ce:	xor    r14d,r14d
  4a87d1:	mov    QWORD PTR [rsp+0x98],0x0
  4a87dd:	test   esi,esi
  4a87df:	jns    4a878f 
  4a87e1:	cmp    rbx,QWORD PTR [rsp+0x10]
  4a87e6:	jae    4a8f7d 
  4a87ec:	cmp    rbx,QWORD PTR [rsp+0x8]
  4a87f1:	jae    4a8f97 
  4a87f7:	mov    rcx,QWORD PTR [rsp+0x18]
  4a87fc:	mov    BYTE PTR [rcx+rbx*1],0x1
  4a8800:	mov    dl,0x1
  4a8802:	mov    ecx,0x1
  4a8807:	mov    QWORD PTR [rsp+0x30],rcx
  4a880c:	mov    QWORD PTR [rsp+0x38],0x0
  4a8815:	mov    QWORD PTR [rsp+0x120],0x0
  4a8821:	test   edi,edi
  4a8823:	js     4a88ad 
  4a8829:	test   r8d,r8d
  4a882c:	js     4a892b 
  4a8832:	test   dl,dl
  4a8834:	je     4a8700 
  4a883a:	mov    r10,QWORD PTR [rsp+0x20]
  4a883f:	mov    r11,QWORD PTR [rsp+0x80]
  4a8847:	mov    r9,QWORD PTR [rsp+0x38]
  4a884c:	mov    r13,QWORD PTR [rsp+0x30]
  4a8851:	jmp    4a8910 
  4a8856:	cs nop WORD PTR [rax+rax*1+0x0]
  4a8860:	mov    QWORD PTR [rsp+0x28],r9
  4a8865:	xor    r15d,r15d
  4a8868:	mov    r9,rcx
  4a886b:	jmp    4a8c58 
  4a8870:	mov    rcx,QWORD PTR [rsp+0x28]
  4a8875:	mov    QWORD PTR [rsp+0x40],rcx
  4a887a:	mov    QWORD PTR [rsp+0x48],r14
  4a887f:	mov    r13,QWORD PTR [rsp+0x30]
  4a8884:	mov    QWORD PTR [rsp+0x50],r13
  4a8889:	mov    r9,QWORD PTR [rsp+0x38]
  4a888e:	mov    QWORD PTR [rsp+0x58],r9
  4a8893:	mov    r15,QWORD PTR [rsp+0x148]
  4a889b:	mov    r10,QWORD PTR [rsp+0x20]
  4a88a0:	mov    r11,QWORD PTR [rsp+0x80]
  4a88a8:	jmp    4a899c 
  4a88ad:	mov    rdx,QWORD PTR [rsp+0x110]
  4a88b5:	cmp    rdx,QWORD PTR [rsp+0x10]
  4a88ba:	jae    4a9032 
  4a88c0:	cmp    rdx,QWORD PTR [rsp+0x8]
  4a88c5:	mov    r11,QWORD PTR [rsp+0x80]
  4a88cd:	mov    r9,QWORD PTR [rsp+0x38]
  4a88d2:	mov    r13,QWORD PTR [rsp+0x30]
  4a88d7:	jae    4a904c 
  4a88dd:	mov    rcx,QWORD PTR [rsp+0x18]
  4a88e2:	mov    BYTE PTR [rcx+rdx*1],0x1
  4a88e6:	mov    QWORD PTR [rsp+0x60],0x1
  4a88ef:	mov    QWORD PTR [rsp+0x68],0x0
  4a88f8:	mov    ecx,0x1
  4a88fd:	mov    QWORD PTR [rsp+0x88],rcx
  4a8905:	mov    r10d,0x0
  4a890b:	test   r8d,r8d
  4a890e:	js     4a893a 
  4a8910:	mov    rcx,QWORD PTR [rsp+0x28]
  4a8915:	mov    QWORD PTR [rsp+0x40],rcx
  4a891a:	mov    QWORD PTR [rsp+0x48],r14
  4a891f:	mov    QWORD PTR [rsp+0x50],r13
  4a8924:	mov    QWORD PTR [rsp+0x58],r9
  4a8929:	jmp    4a899c 
  4a892b:	mov    r10,QWORD PTR [rsp+0x20]
  4a8930:	mov    r9,QWORD PTR [rsp+0x38]
  4a8935:	mov    r13,QWORD PTR [rsp+0x30]
  4a893a:	mov    rcx,QWORD PTR [rsp+0x28]
  4a893f:	mov    QWORD PTR [rsp+0x40],rcx
  4a8944:	mov    QWORD PTR [rsp+0x48],r14
  4a8949:	mov    QWORD PTR [rsp+0x50],r13
  4a894e:	mov    QWORD PTR [rsp+0x58],r9
  4a8953:	mov    rcx,QWORD PTR [rsp+0x108]
  4a895b:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8960:	jae    4a9018 
  4a8966:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a896b:	jae    4a8feb 
  4a8971:	mov    rdx,QWORD PTR [rsp+0x18]
  4a8976:	mov    BYTE PTR [rdx+rcx*1],0x1
  4a897a:	mov    QWORD PTR [rsp+0x70],0x1
  4a8983:	mov    QWORD PTR [rsp+0x78],0x0
  4a898c:	mov    ecx,0x1
  4a8991:	mov    QWORD PTR [rsp+0x90],rcx
  4a8999:	xor    r11d,r11d
  4a899c:	mov    DWORD PTR [rsp+0xb8],eax
  4a89a3:	mov    DWORD PTR [rsp+0xc8],esi
  4a89aa:	mov    DWORD PTR [rsp+0xd8],edi
  4a89b1:	mov    DWORD PTR [rsp+0xe8],r8d
  4a89b9:	cmp    r15,0x100
  4a89c0:	mov    rbp,QWORD PTR [rsp+0x150]
  4a89c8:	jne    4a8c50 
  4a89ce:	mov    rbx,QWORD PTR [r12+0x2b0]
  4a89d6:	add    rbx,QWORD PTR [r12+0x270]
  4a89de:	mov    r15d,0x100
  4a89e4:	cmp    rbx,0x20
  4a89e8:	ja     4a8c50 
  4a89ee:	shl    rbx,0x6
  4a89f2:	cmp    rbx,0x201
  4a89f9:	mov    eax,0x200
  4a89fe:	cmovb  rbx,rax
  4a8a02:	mov    rcx,QWORD PTR [rsp+0x98]
  4a8a0a:	cmp    rcx,rbx
  4a8a0d:	mov    rax,QWORD PTR [rsp+0x120]
  4a8a15:	mov    QWORD PTR [rsp+0x80],r11
  4a8a1d:	mov    QWORD PTR [rsp+0x20],rbx
  4a8a22:	jb     4a8aaf 
  4a8a28:	mov    QWORD PTR [rsp+0x30],r13
  4a8a2d:	mov    r13,r10
  4a8a30:	lea    rdi,[rsp+0x130]
  4a8a38:	mov    rsi,r12
  4a8a3b:	mov    rdx,QWORD PTR [rsp+0x28]
  4a8a40:	mov    rbx,r9
  4a8a43:	call   5e7800 
  4a8a48:	mov    r9,rbx
  4a8a4b:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8a53:	jne    4a8a78 
  4a8a55:	mov    rcx,QWORD PTR [rsp]
  4a8a59:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8a5e:	jae    4a9094 
  4a8a64:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8a69:	jae    4a8f9b 
  4a8a6f:	mov    rax,QWORD PTR [rsp+0x18]
  4a8a74:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8a78:	mov    QWORD PTR [rsp+0x40],0x1
  4a8a81:	mov    QWORD PTR [rsp+0x48],0x0
  4a8a8a:	mov    eax,0x1
  4a8a8f:	mov    QWORD PTR [rsp+0x28],rax
  4a8a94:	xor    r14d,r14d
  4a8a97:	mov    rax,r9
  4a8a9a:	mov    r10,r13
  4a8a9d:	mov    r11,QWORD PTR [rsp+0x80]
  4a8aa5:	mov    r13,QWORD PTR [rsp+0x30]
  4a8aaa:	mov    rbx,QWORD PTR [rsp+0x20]
  4a8aaf:	cmp    rax,rbx
  4a8ab2:	jb     4a8b24 
  4a8ab4:	lea    rdi,[rsp+0x130]
  4a8abc:	mov    rsi,r12
  4a8abf:	mov    rdx,r13
  4a8ac2:	mov    rcx,rax
  4a8ac5:	mov    r13,r10
  4a8ac8:	call   5e7800 
  4a8acd:	mov    r10,r13
  4a8ad0:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8ad8:	jne    4a8b01 
  4a8ada:	mov    rcx,QWORD PTR [rsp+0x128]
  4a8ae2:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8ae7:	jae    4a9076 
  4a8aed:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8af2:	jae    4a8feb 
  4a8af8:	mov    rax,QWORD PTR [rsp+0x18]
  4a8afd:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8b01:	mov    QWORD PTR [rsp+0x50],0x1
  4a8b0a:	mov    QWORD PTR [rsp+0x58],0x0
  4a8b13:	mov    r13d,0x1
  4a8b19:	xor    r9d,r9d
  4a8b1c:	mov    r11,QWORD PTR [rsp+0x80]
  4a8b24:	cmp    r10,rbx
  4a8b27:	jb     4a8bb0 
  4a8b2d:	mov    QWORD PTR [rsp+0x38],r9
  4a8b32:	lea    rdi,[rsp+0x130]
  4a8b3a:	mov    rsi,r12
  4a8b3d:	mov    rdx,QWORD PTR [rsp+0x88]
  4a8b45:	mov    rcx,r10
  4a8b48:	mov    rbx,r11
  4a8b4b:	call   5e7800 
  4a8b50:	mov    r11,rbx
  4a8b53:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8b5b:	jne    4a8b84 
  4a8b5d:	mov    rcx,QWORD PTR [rsp+0x110]
  4a8b65:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8b6a:	jae    4a9090 
  4a8b70:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8b75:	jae    4a8feb 
  4a8b7b:	mov    rax,QWORD PTR [rsp+0x18]
  4a8b80:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8b84:	mov    QWORD PTR [rsp+0x60],0x1
  4a8b8d:	mov    QWORD PTR [rsp+0x68],0x0
  4a8b96:	mov    eax,0x1
  4a8b9b:	mov    QWORD PTR [rsp+0x88],rax
  4a8ba3:	xor    r10d,r10d
  4a8ba6:	mov    r9,QWORD PTR [rsp+0x38]
  4a8bab:	mov    rbx,QWORD PTR [rsp+0x20]
  4a8bb0:	cmp    r11,rbx
  4a8bb3:	jb     4a8c58 
  4a8bb9:	mov    QWORD PTR [rsp+0x20],r10
  4a8bbe:	mov    rax,QWORD PTR [rsp+0x108]
  4a8bc6:	mov    QWORD PTR [rsp],rax
  4a8bca:	lea    rdi,[rsp+0x130]
  4a8bd2:	mov    rsi,r12
  4a8bd5:	mov    rdx,QWORD PTR [rsp+0x90]
  4a8bdd:	mov    rcx,r11
  4a8be0:	mov    rbx,r9
  4a8be3:	call   5e7800 
  4a8be8:	mov    r9,rbx
  4a8beb:	cmp    DWORD PTR [rsp+0x130],0x1
  4a8bf3:	jne    4a8c18 
  4a8bf5:	mov    rcx,QWORD PTR [rsp]
  4a8bf9:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8bfe:	jae    4a9094 
  4a8c04:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8c09:	jae    4a8f9b 
  4a8c0f:	mov    rax,QWORD PTR [rsp+0x18]
  4a8c14:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8c18:	mov    QWORD PTR [rsp+0x70],0x1
  4a8c21:	mov    QWORD PTR [rsp+0x78],0x0
  4a8c2a:	mov    eax,0x1
  4a8c2f:	mov    QWORD PTR [rsp+0x90],rax
  4a8c37:	xor    r11d,r11d
  4a8c3a:	mov    r10,QWORD PTR [rsp+0x20]
  4a8c3f:	jmp    4a8c58 
  4a8c41:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8c50:	mov    r14,QWORD PTR [rsp+0x98]
  4a8c58:	test   r14,r14
  4a8c5b:	je     4a8c7b 
  4a8c5d:	mov    rax,r14
  4a8c60:	sub    rax,r15
  4a8c63:	jb     4a8f67 
  4a8c69:	mov    rcx,QWORD PTR [rsp+0x28]
  4a8c6e:	add    rcx,r15
  4a8c71:	mov    QWORD PTR [rsp+0x40],rcx
  4a8c76:	mov    QWORD PTR [rsp+0x48],rax
  4a8c7b:	test   r9,r9
  4a8c7e:	je     4a8c9c 
  4a8c80:	mov    rax,r9
  4a8c83:	mov    r14,r9
  4a8c86:	sub    rax,r15
  4a8c89:	jb     4a8f67 
  4a8c8f:	add    r13,r15
  4a8c92:	mov    QWORD PTR [rsp+0x50],r13
  4a8c97:	mov    QWORD PTR [rsp+0x58],rax
  4a8c9c:	test   r10,r10
  4a8c9f:	je     4a8cc5 
  4a8ca1:	mov    rax,r10
  4a8ca4:	mov    r14,r10
  4a8ca7:	sub    rax,r15
  4a8caa:	jb     4a8f67 
  4a8cb0:	mov    rcx,QWORD PTR [rsp+0x88]
  4a8cb8:	add    rcx,r15
  4a8cbb:	mov    QWORD PTR [rsp+0x60],rcx
  4a8cc0:	mov    QWORD PTR [rsp+0x68],rax
  4a8cc5:	test   r11,r11
  4a8cc8:	je     4a82b2 
  4a8cce:	mov    rax,r11
  4a8cd1:	mov    r14,r11
  4a8cd4:	sub    rax,r15
  4a8cd7:	jb     4a8f67 
  4a8cdd:	mov    rcx,QWORD PTR [rsp+0x90]
  4a8ce5:	add    rcx,r15
  4a8ce8:	mov    QWORD PTR [rsp+0x70],rcx
  4a8ced:	mov    QWORD PTR [rsp+0x78],rax
  4a8cf2:	jmp    4a82b2 
  4a8cf7:	lea    rsi,[rsp+0xb0]
  4a8cff:	lea    rdx,[rsp+0x40]
  4a8d04:	mov    rdi,r12
  4a8d07:	call   60f250 
  4a8d0c:	mov    r8,QWORD PTR [rsp+0xc0]
  4a8d14:	mov    r9d,DWORD PTR [rsp+0xc8]
  4a8d1c:	mov    rdx,QWORD PTR [rsp+0xd0]
  4a8d24:	mov    esi,DWORD PTR [rsp+0xd8]
  4a8d2b:	mov    rax,QWORD PTR [rsp+0xe0]
  4a8d33:	mov    ecx,DWORD PTR [rsp+0xe8]
  4a8d3a:	mov    rdi,QWORD PTR [rsp+0x48]
  4a8d3f:	test   rdi,rdi
  4a8d42:	je     4a8dca 
  4a8d48:	mov    r10,QWORD PTR [rsp+0xb0]
  4a8d50:	mov    r11,QWORD PTR [rsp+0x40]
  4a8d55:	mov    ebp,DWORD PTR [rsp+0xb8]
  4a8d5c:	mov    rbx,QWORD PTR [r10+0x210]
  4a8d63:	mov    r14d,DWORD PTR [r10+0x218]
  4a8d6a:	sub    rbx,r14
  4a8d6d:	shl    rbx,0x2
  4a8d71:	add    rbx,QWORD PTR [r10+0x208]
  4a8d78:	xor    r14d,r14d
  4a8d7b:	nop    DWORD PTR [rax+rax*1+0x0]
  4a8d80:	movzx  r15d,BYTE PTR [r11+r14*1]
  4a8d85:	movzx  r15d,WORD PTR [r10+r15*2]
  4a8d8a:	add    r15,rbx
  4a8d8d:	movsxd r12,ebp
  4a8d90:	mov    ebp,DWORD PTR [r15+r12*4]
  4a8d94:	test   ebp,ebp
  4a8d96:	js     4a8da2 
  4a8d98:	inc    r14
  4a8d9b:	cmp    rdi,r14
  4a8d9e:	jne    4a8d80 
  4a8da0:	jmp    4a8dca 
  4a8da2:	mov    rdi,QWORD PTR [rsp+0xf0]
  4a8daa:	cmp    rdi,QWORD PTR [rsp+0x10]
  4a8daf:	jae    4a8fc7 
  4a8db5:	cmp    rdi,QWORD PTR [rsp+0x8]
  4a8dba:	jae    4a8fd9 
  4a8dc0:	mov    r10,QWORD PTR [rsp+0x18]
  4a8dc5:	mov    BYTE PTR [r10+rdi*1],0x1
  4a8dca:	mov    rdi,QWORD PTR [rsp+0x58]
  4a8dcf:	test   rdi,rdi
  4a8dd2:	mov    r15,QWORD PTR [rsp+0x8]
  4a8dd7:	mov    r12,QWORD PTR [rsp+0x10]
  4a8ddc:	je     4a8e31 
  4a8dde:	mov    r10,QWORD PTR [rsp+0x50]
  4a8de3:	mov    r11,QWORD PTR [r8+0x210]
  4a8dea:	mov    ebx,DWORD PTR [r8+0x218]
  4a8df1:	sub    r11,rbx
  4a8df4:	shl    r11,0x2
  4a8df8:	add    r11,QWORD PTR [r8+0x208]
  4a8dff:	xor    ebx,ebx
  4a8e01:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8e10:	movzx  r14d,BYTE PTR [r10+rbx*1]
  4a8e15:	movzx  r14d,WORD PTR [r8+r14*2]
  4a8e1a:	add    r14,r11
  4a8e1d:	movsxd r9,r9d
  4a8e20:	mov    r9d,DWORD PTR [r14+r9*4]
  4a8e24:	test   r9d,r9d
  4a8e27:	js     4a8e3d 
  4a8e29:	inc    rbx
  4a8e2c:	cmp    rdi,rbx
  4a8e2f:	jne    4a8e10 
  4a8e31:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8e36:	test   rdi,rdi
  4a8e39:	jne    4a8e6b 
  4a8e3b:	jmp    4a8eb0 
  4a8e3d:	mov    rdi,QWORD PTR [rsp+0xf8]
  4a8e45:	cmp    rdi,r12
  4a8e48:	jae    4a8fc7 
  4a8e4e:	cmp    rdi,r15
  4a8e51:	jae    4a8fd9 
  4a8e57:	mov    r8,QWORD PTR [rsp+0x18]
  4a8e5c:	mov    BYTE PTR [r8+rdi*1],0x1
  4a8e61:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8e66:	test   rdi,rdi
  4a8e69:	je     4a8eb0 
  4a8e6b:	mov    r8,QWORD PTR [rsp+0x60]
  4a8e70:	mov    r9,QWORD PTR [rdx+0x210]
  4a8e77:	mov    r10d,DWORD PTR [rdx+0x218]
  4a8e7e:	sub    r9,r10
  4a8e81:	shl    r9,0x2
  4a8e85:	add    r9,QWORD PTR [rdx+0x208]
  4a8e8c:	xor    r10d,r10d
  4a8e8f:	nop
  4a8e90:	movzx  r11d,BYTE PTR [r8+r10*1]
  4a8e95:	movzx  r11d,WORD PTR [rdx+r11*2]
  4a8e9a:	add    r11,r9
  4a8e9d:	movsxd rsi,esi
  4a8ea0:	mov    esi,DWORD PTR [r11+rsi*4]
  4a8ea4:	test   esi,esi
  4a8ea6:	js     4a8ebf 
  4a8ea8:	inc    r10
  4a8eab:	cmp    rdi,r10
  4a8eae:	jne    4a8e90 
  4a8eb0:	mov    rdx,QWORD PTR [rsp+0x78]
  4a8eb5:	test   rdx,rdx
  4a8eb8:	jne    4a8eec 
  4a8eba:	jmp    4a8f55 
  4a8ebf:	mov    rdi,QWORD PTR [rsp+0x100]
  4a8ec7:	cmp    rdi,r12
  4a8eca:	jae    4a8fc7 
  4a8ed0:	cmp    rdi,r15
  4a8ed3:	jae    4a8fd9 
  4a8ed9:	mov    rdx,QWORD PTR [rsp+0x18]
  4a8ede:	mov    BYTE PTR [rdx+rdi*1],0x1
  4a8ee2:	mov    rdx,QWORD PTR [rsp+0x78]
  4a8ee7:	test   rdx,rdx
  4a8eea:	je     4a8f55 
  4a8eec:	mov    rsi,QWORD PTR [rsp+0x70]
  4a8ef1:	mov    rdi,QWORD PTR [rax+0x210]
  4a8ef8:	mov    r8d,DWORD PTR [rax+0x218]
  4a8eff:	sub    rdi,r8
  4a8f02:	shl    rdi,0x2
  4a8f06:	add    rdi,QWORD PTR [rax+0x208]
  4a8f0d:	xor    r8d,r8d
  4a8f10:	movzx  r9d,BYTE PTR [rsi+r8*1]
  4a8f15:	movzx  r9d,WORD PTR [rax+r9*2]
  4a8f1a:	add    r9,rdi
  4a8f1d:	movsxd rcx,ecx
  4a8f20:	mov    ecx,DWORD PTR [r9+rcx*4]
  4a8f24:	test   ecx,ecx
  4a8f26:	js     4a8f32 
  4a8f28:	inc    r8
  4a8f2b:	cmp    rdx,r8
  4a8f2e:	jne    4a8f10 
  4a8f30:	jmp    4a8f55 
  4a8f32:	mov    rdi,QWORD PTR [rsp+0x108]
  4a8f3a:	cmp    rdi,r12
  4a8f3d:	jae    4a8fc7 
  4a8f43:	cmp    rdi,r15
  4a8f46:	jae    4a8fd9 
  4a8f4c:	mov    rax,QWORD PTR [rsp+0x18]
  4a8f51:	mov    BYTE PTR [rax+rdi*1],0x1
  4a8f55:	add    rsp,0x158
  4a8f5c:	pop    rbx
  4a8f5d:	pop    r12
  4a8f5f:	pop    r13
  4a8f61:	pop    r14
  4a8f63:	pop    r15
  4a8f65:	pop    rbp
  4a8f66:	ret
  4a8f67:	lea    rcx,[rip+0x1ed982]        # 6968f0 
  4a8f6e:	mov    rdi,r15
  4a8f71:	mov    rsi,r14
  4a8f74:	mov    rdx,r14
  4a8f77:	call   QWORD PTR [rip+0x1f6cc3]        # 69fc40 
  4a8f7d:	mov    QWORD PTR [rsp],rbx
  4a8f81:	lea    rdx,[rip+0x1efc80]        # 698c08 
  4a8f88:	mov    rdi,QWORD PTR [rsp]
  4a8f8c:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8f91:	call   QWORD PTR [rip+0x1f6c71]        # 69fc08 
  4a8f97:	mov    QWORD PTR [rsp],rbx
  4a8f9b:	lea    rdx,[rip+0x1f075e]        # 699700 
  4a8fa2:	mov    rdi,QWORD PTR [rsp]
  4a8fa6:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8fab:	call   QWORD PTR [rip+0x1f6c57]        # 69fc08 
  4a8fb1:	lea    rdx,[rip+0x1efc50]        # 698c08 
  4a8fb8:	mov    rdi,QWORD PTR [rsp]
  4a8fbc:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8fc1:	call   QWORD PTR [rip+0x1f6c41]        # 69fc08 
  4a8fc7:	lea    rdx,[rip+0x1efc3a]        # 698c08 
  4a8fce:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8fd3:	call   QWORD PTR [rip+0x1f6c2f]        # 69fc08 
  4a8fd9:	lea    rdx,[rip+0x1f0720]        # 699700 
  4a8fe0:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8fe5:	call   QWORD PTR [rip+0x1f6c1d]        # 69fc08 
  4a8feb:	mov    QWORD PTR [rsp],rcx
  4a8fef:	lea    rdx,[rip+0x1f070a]        # 699700 
  4a8ff6:	mov    rdi,QWORD PTR [rsp]
  4a8ffa:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8fff:	call   QWORD PTR [rip+0x1f6c03]        # 69fc08 
  4a9005:	lea    r8,[rip+0x1f2dc4]        # 69bdd0 
  4a900c:	mov    rsi,rcx
  4a900f:	mov    rdx,rax
  4a9012:	call   QWORD PTR [rip+0x1f6d88]        # 69fda0 
  4a9018:	mov    QWORD PTR [rsp],rcx
  4a901c:	lea    rdx,[rip+0x1efbe5]        # 698c08 
  4a9023:	mov    rdi,QWORD PTR [rsp]
  4a9027:	mov    rsi,QWORD PTR [rsp+0x10]
  4a902c:	call   QWORD PTR [rip+0x1f6bd6]        # 69fc08 
  4a9032:	mov    QWORD PTR [rsp],rdx
  4a9036:	lea    rdx,[rip+0x1efbcb]        # 698c08 
  4a903d:	mov    rdi,QWORD PTR [rsp]
  4a9041:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9046:	call   QWORD PTR [rip+0x1f6bbc]        # 69fc08 
  4a904c:	mov    QWORD PTR [rsp],rdx
  4a9050:	lea    rdx,[rip+0x1f06a9]        # 699700 
  4a9057:	mov    rdi,QWORD PTR [rsp]
  4a905b:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9060:	call   QWORD PTR [rip+0x1f6ba2]        # 69fc08 
  4a9066:	lea    r8,[rip+0x1f2d7b]        # 69bde8 
  4a906d:	mov    rsi,rcx
  4a9070:	call   QWORD PTR [rip+0x1f6d2a]        # 69fda0 
  4a9076:	mov    QWORD PTR [rsp],rcx
  4a907a:	lea    rdx,[rip+0x1ed857]        # 6968d8 
  4a9081:	mov    rdi,QWORD PTR [rsp]
  4a9085:	mov    rsi,QWORD PTR [rsp+0x10]
  4a908a:	call   QWORD PTR [rip+0x1f6b78]        # 69fc08 
  4a9090:	mov    QWORD PTR [rsp],rcx
  4a9094:	lea    rdx,[rip+0x1ed83d]        # 6968d8 
  4a909b:	mov    rdi,QWORD PTR [rsp]
  4a909f:	mov    rsi,QWORD PTR [rsp+0x10]
  4a90a4:	call   QWORD PTR [rip+0x1f6b5e]        # 69fc08 
