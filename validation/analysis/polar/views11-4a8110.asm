
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

00000000004a8110 :
  4a8110:	push   rbp
  4a8111:	push   r15
  4a8113:	push   r14
  4a8115:	push   r13
  4a8117:	push   r12
  4a8119:	push   rbx
  4a811a:	sub    rsp,0x168
  4a8121:	mov    QWORD PTR [rsp+0x8],r9
  4a8126:	mov    QWORD PTR [rsp+0x18],r8
  4a812b:	mov    DWORD PTR [rsp+0xbc],esi
  4a8132:	mov    QWORD PTR [rsp+0xc0],rdi
  4a813a:	mov    DWORD PTR [rsp+0xc8],0x0
  4a8145:	mov    QWORD PTR [rsp+0xd0],rdi
  4a814d:	mov    DWORD PTR [rsp+0xd8],0x0
  4a8158:	mov    QWORD PTR [rsp+0xe0],rdi
  4a8160:	mov    DWORD PTR [rsp+0xe8],0x0
  4a816b:	mov    QWORD PTR [rsp+0x88],rdi
  4a8173:	mov    QWORD PTR [rsp+0xf0],rdi
  4a817b:	mov    DWORD PTR [rsp+0xf8],0x0
  4a8186:	pxor   xmm0,xmm0
  4a818a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4a8193:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4a819c:	mov    QWORD PTR [rsp+0x40],0x1
  4a81a5:	mov    QWORD PTR [rsp+0x48],0x0
  4a81ae:	mov    QWORD PTR [rsp+0x50],0x1
  4a81b7:	mov    QWORD PTR [rsp+0x58],0x0
  4a81c0:	mov    QWORD PTR [rsp+0x60],0x1
  4a81c9:	mov    QWORD PTR [rsp+0x68],0x0
  4a81d2:	mov    QWORD PTR [rsp+0x70],0x1
  4a81db:	mov    QWORD PTR [rsp+0x78],0x0
  4a81e4:	mov    QWORD PTR [rsp+0x10],rcx
  4a81e9:	shl    rcx,0x4
  4a81ed:	mov    QWORD PTR [rsp+0xa8],rdx
  4a81f5:	add    rcx,rdx
  4a81f8:	mov    QWORD PTR [rsp+0x128],rcx
  4a8200:	mov    QWORD PTR [rsp+0xa0],0x0
  4a820c:	test   BYTE PTR [rsp+0xbc],0x1
  4a8214:	je     4a8460 
  4a821a:	mov    eax,0x4
  4a821f:	xor    esi,esi
  4a8221:	mov    rbx,QWORD PTR [rsp+0x128]
  4a8229:	movabs r14,0x8080808080808080
  4a8233:	mov    r15,QWORD PTR [rsp+0xa8]
  4a823b:	mov    r13,QWORD PTR [rsp+0xa0]
  4a8243:	lea    r8,[rsi*8+0x4]
  4a824b:	inc    rsi
  4a824e:	neg    rax
  4a8251:	mov    r12,QWORD PTR [rsp+0x88]
  4a8259:	nop    DWORD PTR [rax+0x0]
  4a8260:	cmp    QWORD PTR [rsp+r8*2+0x40],0x0
  4a8266:	je     4a8293 
  4a8268:	add    r8,0x8
  4a826c:	lea    rcx,[rax+rsi*1]
  4a8270:	inc    rcx
  4a8273:	inc    rsi
  4a8276:	cmp    rcx,0x1
  4a827a:	jne    4a8260 
  4a827c:	jmp    4a8550 
  4a8281:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8290:	inc    r13
  4a8293:	cmp    r15,rbx
  4a8296:	je     4a8cb5 
  4a829c:	mov    rax,r15
  4a829f:	add    r15,0x10
  4a82a3:	mov    rcx,QWORD PTR [rax+0x8]
  4a82a7:	test   rcx,rcx
  4a82aa:	je     4a8290 
  4a82ac:	mov    rdi,QWORD PTR [rax]
  4a82af:	cmp    BYTE PTR [rdi],0x0
  4a82b2:	js     4a845b 
  4a82b8:	mov    rdx,rcx
  4a82bb:	and    rdx,0xffffffffffffffc0
  4a82bf:	lea    r9,[rdi+rdx*1]
  4a82c3:	test   rdx,rdx
  4a82c6:	je     4a8312 
  4a82c8:	xor    eax,eax
  4a82ca:	nop    WORD PTR [rax+rax*1+0x0]
  4a82d0:	lea    r10,[rdi+rax*1]
  4a82d4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4a82d9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4a82df:	por    xmm1,xmm0
  4a82e3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4a82e9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4a82ef:	por    xmm2,xmm0
  4a82f3:	por    xmm2,xmm1
  4a82f7:	pmovmskb r11d,xmm2
  4a82fc:	test   r11d,r11d
  4a82ff:	jne    4a8400 
  4a8305:	add    rax,0x40
  4a8309:	add    r10,0x40
  4a830d:	cmp    r10,r9
  4a8310:	jne    4a82d0 
  4a8312:	mov    rax,rcx
  4a8315:	movabs r10,0x7fffffffffffffc0
  4a831f:	and    rax,r10
  4a8322:	add    rax,rdi
  4a8325:	mov    r10,rcx
  4a8328:	and    r10,0x38
  4a832c:	je     4a8353 
  4a832e:	xor    r11d,r11d
  4a8331:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8340:	test   QWORD PTR [rax+r11*1],r14
  4a8344:	jne    4a83d7 
  4a834a:	add    r11,0x8
  4a834e:	cmp    r10,r11
  4a8351:	jne    4a8340 
  4a8353:	mov    r11d,ecx
  4a8356:	and    r11d,0x7
  4a835a:	je     4a8290 
  4a8360:	cmp    BYTE PTR [rax+r10*1],0x0
  4a8365:	js     4a83d7 
  4a8367:	cmp    r11d,0x1
  4a836b:	je     4a8290 
  4a8371:	cmp    BYTE PTR [rax+r10*1+0x1],0x0
  4a8377:	js     4a83d7 
  4a8379:	cmp    r11d,0x2
  4a837d:	je     4a8290 
  4a8383:	cmp    BYTE PTR [rax+r10*1+0x2],0x0
  4a8389:	js     4a83d7 
  4a838b:	cmp    r11d,0x3
  4a838f:	je     4a8290 
  4a8395:	cmp    BYTE PTR [rax+r10*1+0x3],0x0
  4a839b:	js     4a83d7 
  4a839d:	cmp    r11d,0x4
  4a83a1:	je     4a8290 
  4a83a7:	cmp    BYTE PTR [rax+r10*1+0x4],0x0
  4a83ad:	js     4a83d7 
  4a83af:	cmp    r11d,0x5
  4a83b3:	je     4a8290 
  4a83b9:	cmp    BYTE PTR [rax+r10*1+0x5],0x0
  4a83bf:	js     4a83d7 
  4a83c1:	cmp    r11d,0x6
  4a83c5:	je     4a8290 
  4a83cb:	cmp    BYTE PTR [rax+r10*1+0x6],0x0
  4a83d1:	jns    4a8290 
  4a83d7:	test   rdx,rdx
  4a83da:	je     4a83eb 
  4a83dc:	cmp    rdx,rcx
  4a83df:	je     4a83eb 
  4a83e1:	cmp    BYTE PTR [r9],0xc0
  4a83e5:	jl     4a9006 
  4a83eb:	and    ecx,0x3f
  4a83ee:	mov    r10,r9
  4a83f1:	jmp    4a841e 
  4a83f3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8400:	test   rax,rax
  4a8403:	je     4a841b 
  4a8405:	cmp    rcx,rax
  4a8408:	jbe    4a8415 
  4a840a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4a840e:	jge    4a841b 
  4a8410:	jmp    4a8fbf 
  4a8415:	jne    4a8fbf 
  4a841b:	sub    rcx,rax
  4a841e:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4a842a:	mov    QWORD PTR [rsp+rsi*8+0xf8],r13
  4a8432:	inc    r13
  4a8435:	mov    QWORD PTR [rsp+r8*2+0x38],r10
  4a843a:	mov    QWORD PTR [rsp+r8*2+0x40],rcx
  4a843f:	cmp    rsi,0x5
  4a8443:	mov    eax,0x4
  4a8448:	cmovae rax,rsi
  4a844c:	cmp    rsi,0x3
  4a8450:	jbe    4a8243 
  4a8456:	jmp    4a8550 
  4a845b:	mov    r10,rdi
  4a845e:	jmp    4a841e 
  4a8460:	mov    edx,0x4
  4a8465:	xor    eax,eax
  4a8467:	mov    r9,QWORD PTR [rsp+0x128]
  4a846f:	mov    r15,QWORD PTR [rsp+0xa8]
  4a8477:	mov    r13,QWORD PTR [rsp+0xa0]
  4a847f:	mov    r12,QWORD PTR [rsp+0x88]
  4a8487:	lea    rcx,[rax*8+0x4]
  4a848f:	inc    rax
  4a8492:	neg    rdx
  4a8495:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a84a0:	cmp    QWORD PTR [rsp+rcx*2+0x40],0x0
  4a84a6:	je     4a84d0 
  4a84a8:	add    rcx,0x8
  4a84ac:	lea    rsi,[rdx+rax*1]
  4a84b0:	inc    rsi
  4a84b3:	inc    rax
  4a84b6:	cmp    rsi,0x1
  4a84ba:	jne    4a84a0 
  4a84bc:	jmp    4a8550 
  4a84c1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a84d0:	cmp    r15,r9
  4a84d3:	je     4a8cb5 
  4a84d9:	mov    rsi,r13
  4a84dc:	mov    rdi,r15
  4a84df:	nop
  4a84e0:	mov    rdx,QWORD PTR [rdi+0x8]
  4a84e4:	test   rdx,rdx
  4a84e7:	jne    4a8500 
  4a84e9:	add    rdi,0x10
  4a84ed:	inc    rsi
  4a84f0:	cmp    rdi,r9
  4a84f3:	jne    4a84e0 
  4a84f5:	jmp    4a8cb5 
  4a84fa:	nop    WORD PTR [rax+rax*1+0x0]
  4a8500:	mov    r8,QWORD PTR [rdi]
  4a8503:	lea    r13,[rsi+0x1]
  4a8507:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4a8512:	mov    QWORD PTR [rsp+rax*8+0xf8],rsi
  4a851a:	mov    QWORD PTR [rsp+rcx*2+0x38],r8
  4a851f:	mov    QWORD PTR [rsp+rcx*2+0x40],rdx
  4a8524:	cmp    rax,0x5
  4a8528:	mov    edx,0x4
  4a852d:	cmovae rdx,rax
  4a8531:	lea    r15,[rdi+0x10]
  4a8535:	cmp    rax,0x3
  4a8539:	jbe    4a8487 
  4a853f:	inc    rsi
  4a8542:	add    rdi,0x10
  4a8546:	mov    r13,rsi
  4a8549:	mov    r15,rdi
  4a854c:	nop    DWORD PTR [rax+0x0]
  4a8550:	mov    QWORD PTR [rsp+0xa0],r13
  4a8558:	mov    QWORD PTR [rsp+0xa8],r15
  4a8560:	mov    rbp,QWORD PTR [rsp+0x40]
  4a8565:	mov    rcx,QWORD PTR [rsp+0x48]
  4a856a:	mov    r13,QWORD PTR [rsp+0x50]
  4a856f:	mov    r14,QWORD PTR [rsp+0x58]
  4a8574:	mov    rbx,QWORD PTR [rsp+0x60]
  4a8579:	mov    r10,QWORD PTR [rsp+0x68]
  4a857e:	mov    rax,QWORD PTR [rsp+0x70]
  4a8583:	mov    QWORD PTR [rsp+0x130],rax
  4a858b:	cmp    rcx,r14
  4a858e:	mov    rax,r14
  4a8591:	cmovb  rax,rcx
  4a8595:	mov    r11,QWORD PTR [rsp+0x78]
  4a859a:	cmp    rax,r10
  4a859d:	cmovae rax,r10
  4a85a1:	cmp    rax,r11
  4a85a4:	cmovae rax,r11
  4a85a8:	cmp    rax,0x100
  4a85ae:	mov    r15d,0x100
  4a85b4:	cmovb  r15,rax
  4a85b8:	test   rax,rax
  4a85bb:	je     4a8810 
  4a85c1:	mov    QWORD PTR [rsp+0x80],r11
  4a85c9:	mov    QWORD PTR [rsp+0x30],r10
  4a85ce:	mov    r12,QWORD PTR [rsp+0x88]
  4a85d6:	mov    rax,QWORD PTR [r12+0x208]
  4a85de:	mov    r11d,DWORD PTR [r12+0x218]
  4a85e6:	mov    edx,DWORD PTR [rsp+0xc8]
  4a85ed:	mov    esi,DWORD PTR [rsp+0xd8]
  4a85f4:	mov    edi,DWORD PTR [rsp+0xe8]
  4a85fb:	mov    r9d,DWORD PTR [rsp+0xf8]
  4a8603:	mov    r10,QWORD PTR [rsp+0x100]
  4a860b:	mov    QWORD PTR [rsp],r10
  4a860f:	mov    r8,r13
  4a8612:	mov    r13,QWORD PTR [rsp+0x108]
  4a861a:	mov    r10,QWORD PTR [rsp+0x110]
  4a8622:	mov    QWORD PTR [rsp+0x120],r10
  4a862a:	mov    QWORD PTR [rsp+0x160],r15
  4a8632:	mov    r10,r15
  4a8635:	neg    r10
  4a8638:	mov    r15d,0x1
  4a863e:	mov    QWORD PTR [rsp+0x98],r8
  4a8646:	mov    QWORD PTR [rsp+0x90],r8
  4a864e:	mov    QWORD PTR [rsp+0x38],rbp
  4a8653:	mov    QWORD PTR [rsp+0x28],r14
  4a8658:	mov    QWORD PTR [rsp+0x140],r14
  4a8660:	mov    QWORD PTR [rsp+0x20],rcx
  4a8665:	mov    QWORD PTR [rsp+0xb0],rcx
  4a866d:	mov    QWORD PTR [rsp+0x138],r13
  4a8675:	mov    r14,rbp
  4a8678:	mov    rbp,QWORD PTR [rsp+0x130]
  4a8680:	jmp    4a86a4 
  4a8682:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8690:	lea    rcx,[r10+r15*1]
  4a8694:	inc    rcx
  4a8697:	inc    r15
  4a869a:	cmp    rcx,0x1
  4a869e:	je     4a8823 
  4a86a4:	movzx  ecx,BYTE PTR [r14+r15*1-0x1]
  4a86aa:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a86af:	mov    edx,edx
  4a86b1:	add    rcx,rax
  4a86b4:	mov    edx,DWORD PTR [rcx+rdx*4]
  4a86b7:	mov    rcx,QWORD PTR [rsp+0x98]
  4a86bf:	movzx  ecx,BYTE PTR [rcx+r15*1-0x1]
  4a86c5:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a86ca:	mov    esi,esi
  4a86cc:	add    rcx,rax
  4a86cf:	mov    esi,DWORD PTR [rcx+rsi*4]
  4a86d2:	movzx  ecx,BYTE PTR [rbx+r15*1-0x1]
  4a86d8:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a86dd:	mov    edi,edi
  4a86df:	add    rcx,rax
  4a86e2:	mov    edi,DWORD PTR [rcx+rdi*4]
  4a86e5:	movzx  ecx,BYTE PTR [rbp+r15*1-0x1]
  4a86eb:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a86f0:	mov    r8d,r9d
  4a86f3:	add    rcx,rax
  4a86f6:	mov    r9d,DWORD PTR [rcx+r8*4]
  4a86fa:	cmp    edx,r11d
  4a86fd:	setae  cl
  4a8700:	jae    4a8715 
  4a8702:	cmp    esi,r11d
  4a8705:	jae    4a8715 
  4a8707:	cmp    edi,r11d
  4a870a:	jae    4a8715 
  4a870c:	cmp    r9d,r11d
  4a870f:	jb     4a8690 
  4a8715:	cmp    edx,r11d
  4a8718:	jb     4a877e 
  4a871a:	mov    r13,rbx
  4a871d:	mov    rbx,rbp
  4a8720:	mov    rbp,QWORD PTR [rsp]
  4a8724:	cmp    rbp,QWORD PTR [rsp+0x10]
  4a8729:	jae    4a8f1d 
  4a872f:	cmp    rbp,QWORD PTR [rsp+0x8]
  4a8734:	jae    4a8f51 
  4a873a:	mov    r8,r10
  4a873d:	mov    r10,r14
  4a8740:	mov    r14,QWORD PTR [rsp+0x18]
  4a8745:	mov    BYTE PTR [r14+rbp*1],0x1
  4a874a:	mov    r14d,0x1
  4a8750:	mov    QWORD PTR [rsp+0x38],r14
  4a8755:	mov    QWORD PTR [rsp+0x20],0x0
  4a875e:	mov    QWORD PTR [rsp+0xb0],0x0
  4a876a:	mov    rbp,rbx
  4a876d:	mov    rbx,r13
  4a8770:	mov    r13,QWORD PTR [rsp+0x138]
  4a8778:	mov    r14,r10
  4a877b:	mov    r10,r8
  4a877e:	cmp    esi,r11d
  4a8781:	jb     4a87c8 
  4a8783:	cmp    r13,QWORD PTR [rsp+0x10]
  4a8788:	jae    4a8f33 
  4a878e:	cmp    r13,QWORD PTR [rsp+0x8]
  4a8793:	jae    4a8f4d 
  4a8799:	mov    rcx,QWORD PTR [rsp+0x18]
  4a879e:	mov    BYTE PTR [rcx+r13*1],0x1
  4a87a3:	mov    cl,0x1
  4a87a5:	mov    r8d,0x1
  4a87ab:	mov    QWORD PTR [rsp+0x90],r8
  4a87b3:	mov    QWORD PTR [rsp+0x28],0x0
  4a87bc:	mov    QWORD PTR [rsp+0x140],0x0
  4a87c8:	cmp    edi,r11d
  4a87cb:	jae    4a8860 
  4a87d1:	cmp    r9d,r11d
  4a87d4:	jae    4a88df 
  4a87da:	test   cl,cl
  4a87dc:	je     4a8690 
  4a87e2:	mov    r13,QWORD PTR [rsp+0x90]
  4a87ea:	mov    r10,QWORD PTR [rsp+0x30]
  4a87ef:	mov    r14,QWORD PTR [rsp+0x28]
  4a87f4:	mov    r8,QWORD PTR [rsp+0x38]
  4a87f9:	mov    rcx,QWORD PTR [rsp+0x20]
  4a87fe:	jmp    4a88c1 
  4a8803:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8810:	mov    r8,rbp
  4a8813:	xor    r15d,r15d
  4a8816:	mov    rbp,QWORD PTR [rsp+0x130]
  4a881e:	jmp    4a8b18 
  4a8823:	mov    rax,QWORD PTR [rsp+0x90]
  4a882b:	mov    r8,QWORD PTR [rsp+0x38]
  4a8830:	mov    QWORD PTR [rsp+0x40],r8
  4a8835:	mov    rcx,QWORD PTR [rsp+0x20]
  4a883a:	mov    QWORD PTR [rsp+0x48],rcx
  4a883f:	mov    r13,rax
  4a8842:	mov    QWORD PTR [rsp+0x50],rax
  4a8847:	mov    r14,QWORD PTR [rsp+0x28]
  4a884c:	mov    QWORD PTR [rsp+0x58],r14
  4a8851:	mov    r15,QWORD PTR [rsp+0x160]
  4a8859:	mov    r10,QWORD PTR [rsp+0x30]
  4a885e:	jmp    4a88d5 
  4a8860:	mov    r13,QWORD PTR [rsp+0x90]
  4a8868:	mov    r10,QWORD PTR [rsp+0x120]
  4a8870:	cmp    r10,QWORD PTR [rsp+0x10]
  4a8875:	jae    4a8fd2 
  4a887b:	cmp    r10,QWORD PTR [rsp+0x8]
  4a8880:	mov    r14,QWORD PTR [rsp+0x28]
  4a8885:	mov    r8,QWORD PTR [rsp+0x38]
  4a888a:	mov    rcx,QWORD PTR [rsp+0x20]
  4a888f:	jae    4a8fec 
  4a8895:	mov    rax,QWORD PTR [rsp+0x18]
  4a889a:	mov    BYTE PTR [rax+r10*1],0x1
  4a889f:	mov    QWORD PTR [rsp+0x60],0x1
  4a88a8:	mov    QWORD PTR [rsp+0x68],0x0
  4a88b1:	mov    ebx,0x1
  4a88b6:	mov    r10d,0x0
  4a88bc:	cmp    r9d,r11d
  4a88bf:	jae    4a88fb 
  4a88c1:	mov    QWORD PTR [rsp+0x40],r8
  4a88c6:	mov    QWORD PTR [rsp+0x48],rcx
  4a88cb:	mov    QWORD PTR [rsp+0x50],r13
  4a88d0:	mov    QWORD PTR [rsp+0x58],r14
  4a88d5:	mov    r11,QWORD PTR [rsp+0x80]
  4a88dd:	jmp    4a895a 
  4a88df:	mov    r13,QWORD PTR [rsp+0x90]
  4a88e7:	mov    r10,QWORD PTR [rsp+0x30]
  4a88ec:	mov    r14,QWORD PTR [rsp+0x28]
  4a88f1:	mov    r8,QWORD PTR [rsp+0x38]
  4a88f6:	mov    rcx,QWORD PTR [rsp+0x20]
  4a88fb:	mov    QWORD PTR [rsp+0x40],r8
  4a8900:	mov    QWORD PTR [rsp+0x48],rcx
  4a8905:	mov    QWORD PTR [rsp+0x50],r13
  4a890a:	mov    QWORD PTR [rsp+0x58],r14
  4a890f:	mov    rax,QWORD PTR [rsp+0x118]
  4a8917:	cmp    rax,QWORD PTR [rsp+0x10]
  4a891c:	jae    4a8f8b 
  4a8922:	cmp    rax,QWORD PTR [rsp+0x8]
  4a8927:	jae    4a8fa5 
  4a892d:	mov    rcx,QWORD PTR [rsp+0x18]
  4a8932:	mov    BYTE PTR [rcx+rax*1],0x1
  4a8936:	mov    QWORD PTR [rsp+0x70],0x1
  4a893f:	mov    QWORD PTR [rsp+0x78],0x0
  4a8948:	mov    ebp,0x1
  4a894d:	xor    r11d,r11d
  4a8950:	mov    r14,QWORD PTR [rsp+0x28]
  4a8955:	mov    rcx,QWORD PTR [rsp+0x20]
  4a895a:	mov    DWORD PTR [rsp+0xc8],edx
  4a8961:	mov    DWORD PTR [rsp+0xd8],esi
  4a8968:	mov    DWORD PTR [rsp+0xe8],edi
  4a896f:	mov    DWORD PTR [rsp+0xf8],r9d
  4a8977:	cmp    r15,0x100
  4a897e:	jne    4a8b10 
  4a8984:	mov    QWORD PTR [rsp+0x20],rcx
  4a8989:	mov    rdx,QWORD PTR [r12+0x2b0]
  4a8991:	add    rdx,QWORD PTR [r12+0x270]
  4a8999:	mov    r15d,0x100
  4a899f:	cmp    rdx,0x20
  4a89a3:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a89ab:	ja     4a8b18 
  4a89b1:	shl    rdx,0x6
  4a89b5:	cmp    rdx,0x201
  4a89bc:	mov    eax,0x200
  4a89c1:	cmovb  rdx,rax
  4a89c5:	cmp    rcx,rdx
  4a89c8:	mov    rax,QWORD PTR [rsp+0x140]
  4a89d0:	mov    QWORD PTR [rsp+0x80],r11
  4a89d8:	mov    QWORD PTR [rsp+0x98],rdx
  4a89e0:	jb     4a8a60 
  4a89e2:	mov    QWORD PTR [rsp+0x30],r10
  4a89e7:	lea    rdi,[rsp+0x148]
  4a89ef:	mov    rsi,r12
  4a89f2:	mov    rdx,r8
  4a89f5:	call   5e84f0 
  4a89fa:	cmp    DWORD PTR [rsp+0x148],0x1
  4a8a02:	jne    4a8a27 
  4a8a04:	mov    rdx,QWORD PTR [rsp]
  4a8a08:	cmp    rdx,QWORD PTR [rsp+0x10]
  4a8a0d:	jae    4a904e 
  4a8a13:	cmp    rdx,QWORD PTR [rsp+0x8]
  4a8a18:	jae    4a8f51 
  4a8a1e:	mov    rax,QWORD PTR [rsp+0x18]
  4a8a23:	mov    BYTE PTR [rax+rdx*1],0x1
  4a8a27:	mov    QWORD PTR [rsp+0x40],0x1
  4a8a30:	mov    QWORD PTR [rsp+0x48],0x0
  4a8a39:	mov    r8d,0x1
  4a8a3f:	mov    QWORD PTR [rsp+0x20],0x0
  4a8a48:	mov    rax,r14
  4a8a4b:	mov    r10,QWORD PTR [rsp+0x30]
  4a8a50:	mov    r11,QWORD PTR [rsp+0x80]
  4a8a58:	mov    rdx,QWORD PTR [rsp+0x98]
  4a8a60:	cmp    rax,rdx
  4a8a63:	jb     4a8aeb 
  4a8a69:	mov    QWORD PTR [rsp+0x38],r8
  4a8a6e:	lea    rdi,[rsp+0x148]
  4a8a76:	mov    rsi,r12
  4a8a79:	mov    rdx,r13
  4a8a7c:	mov    rcx,rax
  4a8a7f:	mov    r13,r10
  4a8a82:	call   5e84f0 
  4a8a87:	mov    r10,r13
  4a8a8a:	cmp    DWORD PTR [rsp+0x148],0x1
  4a8a92:	jne    4a8abb 
  4a8a94:	mov    rcx,QWORD PTR [rsp+0x138]
  4a8a9c:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8aa1:	jae    4a9030 
  4a8aa7:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8aac:	jae    4a9016 
  4a8ab2:	mov    rax,QWORD PTR [rsp+0x18]
  4a8ab7:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8abb:	mov    QWORD PTR [rsp+0x50],0x1
  4a8ac4:	mov    QWORD PTR [rsp+0x58],0x0
  4a8acd:	mov    r13d,0x1
  4a8ad3:	xor    r14d,r14d
  4a8ad6:	mov    r11,QWORD PTR [rsp+0x80]
  4a8ade:	mov    r8,QWORD PTR [rsp+0x38]
  4a8ae3:	mov    rdx,QWORD PTR [rsp+0x98]
  4a8aeb:	cmp    r10,rdx
  4a8aee:	mov    QWORD PTR [rsp+0x28],r14
  4a8af3:	jae    4a8ba2 
  4a8af9:	mov    rcx,QWORD PTR [rsp+0x20]
  4a8afe:	cmp    r11,rdx
  4a8b01:	jb     4a8b18 
  4a8b03:	jmp    4a8c2f 
  4a8b08:	nop    DWORD PTR [rax+rax*1+0x0]
  4a8b10:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a8b18:	test   rcx,rcx
  4a8b1b:	je     4a8b36 
  4a8b1d:	mov    rax,rcx
  4a8b20:	sub    rax,r15
  4a8b23:	jb     4a8f07 
  4a8b29:	add    r8,r15
  4a8b2c:	mov    QWORD PTR [rsp+0x40],r8
  4a8b31:	mov    QWORD PTR [rsp+0x48],rax
  4a8b36:	test   r14,r14
  4a8b39:	je     4a8b57 
  4a8b3b:	mov    rax,r14
  4a8b3e:	mov    rcx,r14
  4a8b41:	sub    rax,r15
  4a8b44:	jb     4a8f07 
  4a8b4a:	add    r13,r15
  4a8b4d:	mov    QWORD PTR [rsp+0x50],r13
  4a8b52:	mov    QWORD PTR [rsp+0x58],rax
  4a8b57:	test   r10,r10
  4a8b5a:	je     4a8b78 
  4a8b5c:	mov    rax,r10
  4a8b5f:	mov    rcx,r10
  4a8b62:	sub    rax,r15
  4a8b65:	jb     4a8f07 
  4a8b6b:	add    rbx,r15
  4a8b6e:	mov    QWORD PTR [rsp+0x60],rbx
  4a8b73:	mov    QWORD PTR [rsp+0x68],rax
  4a8b78:	test   r11,r11
  4a8b7b:	je     4a820c 
  4a8b81:	mov    rax,r11
  4a8b84:	mov    rcx,r11
  4a8b87:	sub    rax,r15
  4a8b8a:	jb     4a8f07 
  4a8b90:	add    rbp,r15
  4a8b93:	mov    QWORD PTR [rsp+0x70],rbp
  4a8b98:	mov    QWORD PTR [rsp+0x78],rax
  4a8b9d:	jmp    4a820c 
  4a8ba2:	mov    r12,rdx
  4a8ba5:	lea    rdi,[rsp+0x148]
  4a8bad:	mov    rsi,QWORD PTR [rsp+0x88]
  4a8bb5:	mov    rdx,rbx
  4a8bb8:	mov    rcx,r10
  4a8bbb:	mov    rbx,r8
  4a8bbe:	call   5e84f0 
  4a8bc3:	mov    r8,rbx
  4a8bc6:	mov    r11,QWORD PTR [rsp+0x80]
  4a8bce:	cmp    DWORD PTR [rsp+0x148],0x1
  4a8bd6:	jne    4a8bff 
  4a8bd8:	mov    rcx,QWORD PTR [rsp+0x120]
  4a8be0:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a8be5:	jae    4a9030 
  4a8beb:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a8bf0:	jae    4a9016 
  4a8bf6:	mov    rax,QWORD PTR [rsp+0x18]
  4a8bfb:	mov    BYTE PTR [rax+rcx*1],0x1
  4a8bff:	mov    QWORD PTR [rsp+0x60],0x1
  4a8c08:	mov    QWORD PTR [rsp+0x68],0x0
  4a8c11:	mov    ebx,0x1
  4a8c16:	xor    r10d,r10d
  4a8c19:	mov    r14,QWORD PTR [rsp+0x28]
  4a8c1e:	mov    rcx,QWORD PTR [rsp+0x20]
  4a8c23:	mov    rdx,r12
  4a8c26:	cmp    r11,rdx
  4a8c29:	jb     4a8b18 
  4a8c2f:	mov    QWORD PTR [rsp+0x30],r10
  4a8c34:	mov    r12,QWORD PTR [rsp+0x118]
  4a8c3c:	lea    rdi,[rsp+0x148]
  4a8c44:	mov    rsi,QWORD PTR [rsp+0x88]
  4a8c4c:	mov    rdx,rbp
  4a8c4f:	mov    rcx,r11
  4a8c52:	mov    rbp,r8
  4a8c55:	call   5e84f0 
  4a8c5a:	mov    rcx,QWORD PTR [rsp+0x20]
  4a8c5f:	mov    r8,rbp
  4a8c62:	mov    r14,QWORD PTR [rsp+0x28]
  4a8c67:	cmp    DWORD PTR [rsp+0x148],0x1
  4a8c6f:	jne    4a8c91 
  4a8c71:	cmp    r12,QWORD PTR [rsp+0x10]
  4a8c76:	jae    4a904a 
  4a8c7c:	cmp    r12,QWORD PTR [rsp+0x8]
  4a8c81:	jae    4a9064 
  4a8c87:	mov    rax,QWORD PTR [rsp+0x18]
  4a8c8c:	mov    BYTE PTR [rax+r12*1],0x1
  4a8c91:	mov    QWORD PTR [rsp+0x70],0x1
  4a8c9a:	mov    QWORD PTR [rsp+0x78],0x0
  4a8ca3:	mov    ebp,0x1
  4a8ca8:	xor    r11d,r11d
  4a8cab:	mov    r10,QWORD PTR [rsp+0x30]
  4a8cb0:	jmp    4a8b18 
  4a8cb5:	lea    rsi,[rsp+0xc0]
  4a8cbd:	lea    rdx,[rsp+0x40]
  4a8cc2:	mov    rdi,r12
  4a8cc5:	call   60feb0 
  4a8cca:	mov    r8,QWORD PTR [rsp+0xd0]
  4a8cd2:	mov    r9d,DWORD PTR [rsp+0xd8]
  4a8cda:	mov    rdx,QWORD PTR [rsp+0xe0]
  4a8ce2:	mov    esi,DWORD PTR [rsp+0xe8]
  4a8ce9:	mov    rax,QWORD PTR [rsp+0xf0]
  4a8cf1:	mov    ecx,DWORD PTR [rsp+0xf8]
  4a8cf8:	mov    rdi,QWORD PTR [rsp+0x48]
  4a8cfd:	test   rdi,rdi
  4a8d00:	je     4a8d7c 
  4a8d02:	mov    r10,QWORD PTR [rsp+0xc0]
  4a8d0a:	mov    r11,QWORD PTR [rsp+0x40]
  4a8d0f:	mov    r14d,DWORD PTR [rsp+0xc8]
  4a8d17:	mov    rbx,QWORD PTR [r10+0x208]
  4a8d1e:	mov    ebp,DWORD PTR [r12+0x218]
  4a8d26:	xor    r15d,r15d
  4a8d29:	nop    DWORD PTR [rax+0x0]
  4a8d30:	movzx  r13d,BYTE PTR [r11+r15*1]
  4a8d35:	movzx  r13d,WORD PTR [r10+r13*2]
  4a8d3a:	add    r13,rbx
  4a8d3d:	mov    r14d,r14d
  4a8d40:	mov    r14d,DWORD PTR [r13+r14*4+0x0]
  4a8d45:	cmp    r14d,ebp
  4a8d48:	jae    4a8d54 
  4a8d4a:	inc    r15
  4a8d4d:	cmp    rdi,r15
  4a8d50:	jne    4a8d30 
  4a8d52:	jmp    4a8d7c 
  4a8d54:	mov    rdi,QWORD PTR [rsp+0x100]
  4a8d5c:	cmp    rdi,QWORD PTR [rsp+0x10]
  4a8d61:	jae    4a8f67 
  4a8d67:	cmp    rdi,QWORD PTR [rsp+0x8]
  4a8d6c:	jae    4a8f79 
  4a8d72:	mov    r10,QWORD PTR [rsp+0x18]
  4a8d77:	mov    BYTE PTR [r10+rdi*1],0x1
  4a8d7c:	mov    rdi,QWORD PTR [rsp+0x58]
  4a8d81:	test   rdi,rdi
  4a8d84:	mov    r13,QWORD PTR [rsp+0x8]
  4a8d89:	mov    rbp,QWORD PTR [rsp+0x10]
  4a8d8e:	je     4a8dd1 
  4a8d90:	mov    r10,QWORD PTR [rsp+0x50]
  4a8d95:	mov    r11,QWORD PTR [r8+0x208]
  4a8d9c:	mov    ebx,DWORD PTR [r12+0x218]
  4a8da4:	xor    r14d,r14d
  4a8da7:	nop    WORD PTR [rax+rax*1+0x0]
  4a8db0:	movzx  r15d,BYTE PTR [r10+r14*1]
  4a8db5:	movzx  r15d,WORD PTR [r8+r15*2]
  4a8dba:	add    r15,r11
  4a8dbd:	mov    r9d,r9d
  4a8dc0:	mov    r9d,DWORD PTR [r15+r9*4]
  4a8dc4:	cmp    r9d,ebx
  4a8dc7:	jae    4a8ddd 
  4a8dc9:	inc    r14
  4a8dcc:	cmp    rdi,r14
  4a8dcf:	jne    4a8db0 
  4a8dd1:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8dd6:	test   rdi,rdi
  4a8dd9:	jne    4a8e0b 
  4a8ddb:	jmp    4a8e4e 
  4a8ddd:	mov    rdi,QWORD PTR [rsp+0x108]
  4a8de5:	cmp    rdi,rbp
  4a8de8:	jae    4a8f67 
  4a8dee:	cmp    rdi,r13
  4a8df1:	jae    4a8f79 
  4a8df7:	mov    r8,QWORD PTR [rsp+0x18]
  4a8dfc:	mov    BYTE PTR [r8+rdi*1],0x1
  4a8e01:	mov    rdi,QWORD PTR [rsp+0x68]
  4a8e06:	test   rdi,rdi
  4a8e09:	je     4a8e4e 
  4a8e0b:	mov    r8,QWORD PTR [rsp+0x60]
  4a8e10:	mov    r9,QWORD PTR [rdx+0x208]
  4a8e17:	mov    r10d,DWORD PTR [r12+0x218]
  4a8e1f:	xor    r11d,r11d
  4a8e22:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8e30:	movzx  ebx,BYTE PTR [r8+r11*1]
  4a8e35:	movzx  ebx,WORD PTR [rdx+rbx*2]
  4a8e39:	add    rbx,r9
  4a8e3c:	mov    esi,esi
  4a8e3e:	mov    esi,DWORD PTR [rbx+rsi*4]
  4a8e41:	cmp    esi,r10d
  4a8e44:	jae    4a8e5d 
  4a8e46:	inc    r11
  4a8e49:	cmp    rdi,r11
  4a8e4c:	jne    4a8e30 
  4a8e4e:	mov    rdx,QWORD PTR [rsp+0x78]
  4a8e53:	test   rdx,rdx
  4a8e56:	jne    4a8e8a 
  4a8e58:	jmp    4a8ef5 
  4a8e5d:	mov    rdi,QWORD PTR [rsp+0x110]
  4a8e65:	cmp    rdi,rbp
  4a8e68:	jae    4a8f67 
  4a8e6e:	cmp    rdi,r13
  4a8e71:	jae    4a8f79 
  4a8e77:	mov    rdx,QWORD PTR [rsp+0x18]
  4a8e7c:	mov    BYTE PTR [rdx+rdi*1],0x1
  4a8e80:	mov    rdx,QWORD PTR [rsp+0x78]
  4a8e85:	test   rdx,rdx
  4a8e88:	je     4a8ef5 
  4a8e8a:	mov    rsi,QWORD PTR [rsp+0x70]
  4a8e8f:	mov    rdi,QWORD PTR [rax+0x208]
  4a8e96:	mov    r8d,DWORD PTR [r12+0x218]
  4a8e9e:	xor    r9d,r9d
  4a8ea1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8eb0:	movzx  r10d,BYTE PTR [rsi+r9*1]
  4a8eb5:	movzx  r10d,WORD PTR [rax+r10*2]
  4a8eba:	add    r10,rdi
  4a8ebd:	mov    ecx,ecx
  4a8ebf:	mov    ecx,DWORD PTR [r10+rcx*4]
  4a8ec3:	cmp    ecx,r8d
  4a8ec6:	jae    4a8ed2 
  4a8ec8:	inc    r9
  4a8ecb:	cmp    rdx,r9
  4a8ece:	jne    4a8eb0 
  4a8ed0:	jmp    4a8ef5 
  4a8ed2:	mov    rdi,QWORD PTR [rsp+0x118]
  4a8eda:	cmp    rdi,rbp
  4a8edd:	jae    4a8f67 
  4a8ee3:	cmp    rdi,r13
  4a8ee6:	jae    4a8f79 
  4a8eec:	mov    rax,QWORD PTR [rsp+0x18]
  4a8ef1:	mov    BYTE PTR [rax+rdi*1],0x1
  4a8ef5:	add    rsp,0x168
  4a8efc:	pop    rbx
  4a8efd:	pop    r12
  4a8eff:	pop    r13
  4a8f01:	pop    r14
  4a8f03:	pop    r15
  4a8f05:	pop    rbp
  4a8f06:	ret
  4a8f07:	mov    rdx,rcx
  4a8f0a:	lea    rcx,[rip+0x1ee537]        # 697448 
  4a8f11:	mov    rdi,r15
  4a8f14:	mov    rsi,rdx
  4a8f17:	call   QWORD PTR [rip+0x1f784b]        # 6a0768 
  4a8f1d:	lea    rdx,[rip+0x1f0854]        # 699778 
  4a8f24:	mov    rdi,QWORD PTR [rsp]
  4a8f28:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8f2d:	call   QWORD PTR [rip+0x1f77fd]        # 6a0730 
  4a8f33:	mov    QWORD PTR [rsp],r13
  4a8f37:	lea    rdx,[rip+0x1f083a]        # 699778 
  4a8f3e:	mov    rdi,QWORD PTR [rsp]
  4a8f42:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8f47:	call   QWORD PTR [rip+0x1f77e3]        # 6a0730 
  4a8f4d:	mov    QWORD PTR [rsp],r13
  4a8f51:	lea    rdx,[rip+0x1f1330]        # 69a288 
  4a8f58:	mov    rdi,QWORD PTR [rsp]
  4a8f5c:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8f61:	call   QWORD PTR [rip+0x1f77c9]        # 6a0730 
  4a8f67:	lea    rdx,[rip+0x1f080a]        # 699778 
  4a8f6e:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8f73:	call   QWORD PTR [rip+0x1f77b7]        # 6a0730 
  4a8f79:	lea    rdx,[rip+0x1f1308]        # 69a288 
  4a8f80:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8f85:	call   QWORD PTR [rip+0x1f77a5]        # 6a0730 
  4a8f8b:	mov    QWORD PTR [rsp],rax
  4a8f8f:	lea    rdx,[rip+0x1f07e2]        # 699778 
  4a8f96:	mov    rdi,QWORD PTR [rsp]
  4a8f9a:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8f9f:	call   QWORD PTR [rip+0x1f778b]        # 6a0730 
  4a8fa5:	mov    QWORD PTR [rsp],rax
  4a8fa9:	lea    rdx,[rip+0x1f12d8]        # 69a288 
  4a8fb0:	mov    rdi,QWORD PTR [rsp]
  4a8fb4:	mov    rsi,QWORD PTR [rsp+0x8]
  4a8fb9:	call   QWORD PTR [rip+0x1f7771]        # 6a0730 
  4a8fbf:	lea    r8,[rip+0x1f3932]        # 69c8f8 
  4a8fc6:	mov    rsi,rcx
  4a8fc9:	mov    rdx,rax
  4a8fcc:	call   QWORD PTR [rip+0x1f78f6]        # 6a08c8 
  4a8fd2:	mov    QWORD PTR [rsp],r10
  4a8fd6:	lea    rdx,[rip+0x1f079b]        # 699778 
  4a8fdd:	mov    rdi,QWORD PTR [rsp]
  4a8fe1:	mov    rsi,QWORD PTR [rsp+0x10]
  4a8fe6:	call   QWORD PTR [rip+0x1f7744]        # 6a0730 
  4a8fec:	mov    QWORD PTR [rsp],r10
  4a8ff0:	lea    rdx,[rip+0x1f1291]        # 69a288 
  4a8ff7:	mov    rdi,QWORD PTR [rsp]
  4a8ffb:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9000:	call   QWORD PTR [rip+0x1f772a]        # 6a0730 
  4a9006:	lea    r8,[rip+0x1f3903]        # 69c910 
  4a900d:	mov    rsi,rcx
  4a9010:	call   QWORD PTR [rip+0x1f78b2]        # 6a08c8 
  4a9016:	mov    QWORD PTR [rsp],rcx
  4a901a:	lea    rdx,[rip+0x1f1267]        # 69a288 
  4a9021:	mov    rdi,QWORD PTR [rsp]
  4a9025:	mov    rsi,QWORD PTR [rsp+0x8]
  4a902a:	call   QWORD PTR [rip+0x1f7700]        # 6a0730 
  4a9030:	mov    QWORD PTR [rsp],rcx
  4a9034:	lea    rdx,[rip+0x1ee3f5]        # 697430 
  4a903b:	mov    rdi,QWORD PTR [rsp]
  4a903f:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9044:	call   QWORD PTR [rip+0x1f76e6]        # 6a0730 
  4a904a:	mov    QWORD PTR [rsp],r12
  4a904e:	lea    rdx,[rip+0x1ee3db]        # 697430 
  4a9055:	mov    rdi,QWORD PTR [rsp]
  4a9059:	mov    rsi,QWORD PTR [rsp+0x10]
  4a905e:	call   QWORD PTR [rip+0x1f76cc]        # 6a0730 
  4a9064:	mov    QWORD PTR [rsp],r12
  4a9068:	lea    rdx,[rip+0x1f1219]        # 69a288 
  4a906f:	mov    rdi,QWORD PTR [rsp]
  4a9073:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9078:	call   QWORD PTR [rip+0x1f76b2]        # 6a0730 
