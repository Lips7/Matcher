
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

00000000004af460 :
  4af460:	push   rbp
  4af461:	push   r15
  4af463:	push   r14
  4af465:	push   r13
  4af467:	push   r12
  4af469:	push   rbx
  4af46a:	sub    rsp,0x258
  4af471:	mov    rbx,rcx
  4af474:	mov    r14,rdx
  4af477:	mov    QWORD PTR [rsp+0x98],r8
  4af47f:	mov    QWORD PTR [rsp+0x130],r8
  4af487:	mov    QWORD PTR [rsp+0x150],r9
  4af48f:	mov    QWORD PTR [rsp+0x138],r9
  4af497:	mov    QWORD PTR [rsp+0xd0],rdi
  4af49f:	mov    QWORD PTR [rsp+0xd8],0x0
  4af4ab:	mov    QWORD PTR [rsp+0xe0],rdi
  4af4b3:	mov    QWORD PTR [rsp+0xe8],0x0
  4af4bf:	mov    QWORD PTR [rsp+0xf0],rdi
  4af4c7:	mov    QWORD PTR [rsp+0xf8],0x0
  4af4d3:	mov    QWORD PTR [rsp+0x70],rdi
  4af4d8:	mov    QWORD PTR [rsp+0x100],rdi
  4af4e0:	mov    QWORD PTR [rsp+0x108],0x0
  4af4ec:	pxor   xmm0,xmm0
  4af4f0:	movdqa XMMWORD PTR [rsp+0x120],xmm0
  4af4f9:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4af502:	mov    QWORD PTR [rsp+0x18],0x1
  4af50b:	mov    QWORD PTR [rsp+0x20],0x0
  4af514:	mov    QWORD PTR [rsp+0x28],0x1
  4af51d:	mov    QWORD PTR [rsp+0x30],0x0
  4af526:	mov    QWORD PTR [rsp+0x38],0x1
  4af52f:	mov    QWORD PTR [rsp+0x40],0x0
  4af538:	mov    QWORD PTR [rsp+0x48],0x1
  4af541:	mov    QWORD PTR [rsp+0x50],0x0
  4af54a:	mov    r12,rcx
  4af54d:	shl    r12,0x4
  4af551:	add    r12,rdx
  4af554:	xor    r13d,r13d
  4af557:	mov    rbp,rdx
  4af55a:	mov    DWORD PTR [rsp+0xac],esi
  4af561:	mov    QWORD PTR [rsp+0x148],r12
  4af569:	mov    QWORD PTR [rsp+0x140],rdx
  4af571:	mov    QWORD PTR [rsp+0x10],rcx
  4af576:	test   sil,0x1
  4af57a:	je     4af7a0 
  4af580:	mov    eax,0x4
  4af585:	xor    r15d,r15d
  4af588:	lea    r8,[r15*8+0x4]
  4af590:	inc    r15
  4af593:	neg    rax
  4af596:	cs nop WORD PTR [rax+rax*1+0x0]
  4af5a0:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4af5a6:	je     4af5d3 
  4af5a8:	add    r8,0x8
  4af5ac:	lea    rcx,[rax+r15*1]
  4af5b0:	inc    rcx
  4af5b3:	inc    r15
  4af5b6:	cmp    rcx,0x1
  4af5ba:	jne    4af5a0 
  4af5bc:	jmp    4af880 
  4af5c1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af5d0:	inc    r13
  4af5d3:	cmp    rbp,r12
  4af5d6:	je     4aff85 
  4af5dc:	mov    rax,rbp
  4af5df:	add    rbp,0x10
  4af5e3:	mov    rcx,QWORD PTR [rax+0x8]
  4af5e7:	lea    rdx,[rcx-0x1]
  4af5eb:	cmp    rdx,0xffe
  4af5f2:	ja     4af5d0 
  4af5f4:	mov    rdi,QWORD PTR [rax]
  4af5f7:	cmp    BYTE PTR [rdi],0x0
  4af5fa:	js     4af79b 
  4af600:	mov    edx,ecx
  4af602:	and    edx,0xfc0
  4af608:	lea    r9,[rdi+rdx*1]
  4af60c:	test   rdx,rdx
  4af60f:	je     4af662 
  4af611:	xor    eax,eax
  4af613:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af620:	lea    r10,[rdi+rax*1]
  4af624:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4af629:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4af62f:	por    xmm1,xmm0
  4af633:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4af639:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4af63f:	por    xmm2,xmm0
  4af643:	por    xmm2,xmm1
  4af647:	pmovmskb r11d,xmm2
  4af64c:	test   r11d,r11d
  4af64f:	jne    4af740 
  4af655:	add    rax,0x40
  4af659:	add    r10,0x40
  4af65d:	cmp    r10,r9
  4af660:	jne    4af620 
  4af662:	mov    rax,rcx
  4af665:	and    rax,0x38
  4af669:	movabs r11,0x8080808080808080
  4af673:	je     4af693 
  4af675:	xor    r10d,r10d
  4af678:	nop    DWORD PTR [rax+rax*1+0x0]
  4af680:	test   QWORD PTR [r9+r10*1],r11
  4af684:	jne    4af717 
  4af68a:	add    r10,0x8
  4af68e:	cmp    rax,r10
  4af691:	jne    4af680 
  4af693:	mov    r10d,ecx
  4af696:	and    r10d,0x7
  4af69a:	je     4af5d0 
  4af6a0:	cmp    BYTE PTR [r9+rax*1],0x0
  4af6a5:	js     4af717 
  4af6a7:	cmp    r10d,0x1
  4af6ab:	je     4af5d0 
  4af6b1:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4af6b7:	js     4af717 
  4af6b9:	cmp    r10d,0x2
  4af6bd:	je     4af5d0 
  4af6c3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4af6c9:	js     4af717 
  4af6cb:	cmp    r10d,0x3
  4af6cf:	je     4af5d0 
  4af6d5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4af6db:	js     4af717 
  4af6dd:	cmp    r10d,0x4
  4af6e1:	je     4af5d0 
  4af6e7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4af6ed:	js     4af717 
  4af6ef:	cmp    r10d,0x5
  4af6f3:	je     4af5d0 
  4af6f9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4af6ff:	js     4af717 
  4af701:	cmp    r10d,0x6
  4af705:	je     4af5d0 
  4af70b:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4af711:	jns    4af5d0 
  4af717:	test   rdx,rdx
  4af71a:	je     4af72b 
  4af71c:	cmp    rdx,rcx
  4af71f:	je     4af72b 
  4af721:	cmp    BYTE PTR [r9],0xc0
  4af725:	jl     4b0261 
  4af72b:	and    ecx,0x3f
  4af72e:	mov    r10,r9
  4af731:	jmp    4af75e 
  4af733:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af740:	test   rax,rax
  4af743:	je     4af75b 
  4af745:	cmp    rcx,rax
  4af748:	jbe    4af755 
  4af74a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4af74e:	jge    4af75b 
  4af750:	jmp    4b024e 
  4af755:	jne    4b024e 
  4af75b:	sub    rcx,rax
  4af75e:	mov    QWORD PTR [rsp+r8*2+0xd0],0x0
  4af76a:	mov    QWORD PTR [rsp+r15*8+0x108],r13
  4af772:	inc    r13
  4af775:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4af77a:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4af77f:	cmp    r15,0x5
  4af783:	mov    eax,0x4
  4af788:	cmovae rax,r15
  4af78c:	cmp    r15,0x3
  4af790:	jbe    4af588 
  4af796:	jmp    4af880 
  4af79b:	mov    r10,rdi
  4af79e:	jmp    4af75e 
  4af7a0:	mov    edx,0x4
  4af7a5:	xor    eax,eax
  4af7a7:	lea    rcx,[rax*8+0x4]
  4af7af:	inc    rax
  4af7b2:	neg    rdx
  4af7b5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af7c0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4af7c6:	je     4af7f0 
  4af7c8:	add    rcx,0x8
  4af7cc:	lea    rdi,[rdx+rax*1]
  4af7d0:	inc    rdi
  4af7d3:	inc    rax
  4af7d6:	cmp    rdi,0x1
  4af7da:	jne    4af7c0 
  4af7dc:	jmp    4af880 
  4af7e1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af7f0:	cmp    rbp,r12
  4af7f3:	je     4aff85 
  4af7f9:	mov    r9,r13
  4af7fc:	mov    rdi,rbp
  4af7ff:	nop
  4af800:	mov    rdx,QWORD PTR [rdi+0x8]
  4af804:	lea    r8,[rdx-0x1]
  4af808:	cmp    r8,0xffe
  4af80f:	jbe    4af830 
  4af811:	add    rdi,0x10
  4af815:	inc    r9
  4af818:	cmp    rdi,r12
  4af81b:	jne    4af800 
  4af81d:	jmp    4aff85 
  4af822:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af830:	mov    r8,QWORD PTR [rdi]
  4af833:	lea    r13,[r9+0x1]
  4af837:	mov    QWORD PTR [rsp+rcx*2+0xd0],0x0
  4af843:	mov    QWORD PTR [rsp+rax*8+0x108],r9
  4af84b:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4af850:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4af855:	cmp    rax,0x5
  4af859:	mov    edx,0x4
  4af85e:	cmovae rdx,rax
  4af862:	lea    rbp,[rdi+0x10]
  4af866:	cmp    rax,0x3
  4af86a:	jbe    4af7a7 
  4af870:	inc    r9
  4af873:	add    rdi,0x10
  4af877:	mov    r13,r9
  4af87a:	mov    rbp,rdi
  4af87d:	nop    DWORD PTR [rax]
  4af880:	mov    r11,QWORD PTR [rsp+0x18]
  4af885:	mov    rdx,QWORD PTR [rsp+0x20]
  4af88a:	mov    r10,QWORD PTR [rsp+0x28]
  4af88f:	mov    r8,QWORD PTR [rsp+0x30]
  4af894:	mov    r9,QWORD PTR [rsp+0x38]
  4af899:	mov    rcx,QWORD PTR [rsp+0x40]
  4af89e:	mov    rax,QWORD PTR [rsp+0x48]
  4af8a3:	mov    QWORD PTR [rsp+0xa0],rax
  4af8ab:	cmp    rdx,r8
  4af8ae:	mov    rdi,r8
  4af8b1:	cmovb  rdi,rdx
  4af8b5:	mov    rax,QWORD PTR [rsp+0x50]
  4af8ba:	cmp    rdi,rcx
  4af8bd:	cmovae rdi,rcx
  4af8c1:	cmp    rdi,rax
  4af8c4:	cmovae rdi,rax
  4af8c8:	test   rdi,rdi
  4af8cb:	je     4afe10 
  4af8d1:	mov    QWORD PTR [rsp+0x8],r8
  4af8d6:	mov    QWORD PTR [rsp+0x60],rcx
  4af8db:	mov    QWORD PTR [rsp+0x160],rbp
  4af8e3:	mov    QWORD PTR [rsp+0x168],r13
  4af8eb:	mov    r15,QWORD PTR [rsp+0x110]
  4af8f3:	mov    rbx,QWORD PTR [rsp+0x118]
  4af8fb:	mov    rcx,r15
  4af8fe:	shl    rcx,0x4
  4af902:	add    rcx,r14
  4af905:	mov    QWORD PTR [rsp+0x1b8],rcx
  4af90d:	mov    rcx,rbx
  4af910:	shl    rcx,0x4
  4af914:	add    rcx,r14
  4af917:	mov    QWORD PTR [rsp+0x1a8],rcx
  4af91f:	mov    r12,QWORD PTR [rsp+0x120]
  4af927:	mov    rcx,r12
  4af92a:	shl    rcx,0x4
  4af92e:	add    rcx,r14
  4af931:	mov    QWORD PTR [rsp+0x198],rcx
  4af939:	mov    r13,QWORD PTR [rsp+0x128]
  4af941:	mov    rcx,r13
  4af944:	shl    rcx,0x4
  4af948:	add    rcx,r14
  4af94b:	mov    QWORD PTR [rsp+0x188],rcx
  4af953:	mov    r8,rdi
  4af956:	mov    rdi,QWORD PTR [rsp+0x70]
  4af95b:	mov    rsi,QWORD PTR [rdi+0x210]
  4af962:	mov    ecx,DWORD PTR [rdi+0x218]
  4af968:	sub    rsi,rcx
  4af96b:	shl    rsi,0x2
  4af96f:	add    rsi,QWORD PTR [rdi+0x208]
  4af976:	mov    QWORD PTR [rsp+0x68],r15
  4af97b:	lea    rdi,[r15+r15*2]
  4af97f:	shl    rdi,0x6
  4af983:	mov    rcx,QWORD PTR [rsp+0x150]
  4af98b:	add    rdi,rcx
  4af98e:	mov    QWORD PTR [rsp+0x1a0],rdi
  4af996:	mov    QWORD PTR [rsp+0xb8],rbx
  4af99e:	lea    rdi,[rbx+rbx*2]
  4af9a2:	shl    rdi,0x6
  4af9a6:	add    rdi,rcx
  4af9a9:	mov    QWORD PTR [rsp+0x190],rdi
  4af9b1:	mov    QWORD PTR [rsp+0x1b0],r12
  4af9b9:	lea    rdi,[r12+r12*2]
  4af9bd:	shl    rdi,0x6
  4af9c1:	add    rdi,rcx
  4af9c4:	mov    QWORD PTR [rsp+0x180],rdi
  4af9cc:	mov    QWORD PTR [rsp+0xc0],r13
  4af9d4:	lea    rdi,[r13*2+0x0]
  4af9dc:	add    rdi,r13
  4af9df:	shl    rdi,0x6
  4af9e3:	add    rdi,rcx
  4af9e6:	mov    QWORD PTR [rsp+0x178],rdi
  4af9ee:	mov    QWORD PTR [rsp+0x158],r8
  4af9f6:	neg    r8
  4af9f9:	mov    QWORD PTR [rsp+0x1c0],r8
  4afa01:	neg    eax
  4afa03:	movzx  eax,ax
  4afa06:	mov    QWORD PTR [rsp+0x170],rax
  4afa0e:	mov    rbx,QWORD PTR [rsp+0xd8]
  4afa16:	mov    r14,QWORD PTR [rsp+0xe8]
  4afa1e:	mov    r12,QWORD PTR [rsp+0xf8]
  4afa26:	mov    rcx,QWORD PTR [rsp+0x108]
  4afa2e:	mov    QWORD PTR [rsp+0x78],rcx
  4afa33:	mov    edi,0x1
  4afa38:	mov    QWORD PTR [rsp+0x80],r9
  4afa40:	mov    QWORD PTR [rsp+0x88],r10
  4afa48:	mov    QWORD PTR [rsp+0x90],r11
  4afa50:	mov    QWORD PTR [rsp+0x58],rdx
  4afa55:	mov    QWORD PTR [rsp+0xb0],rdx
  4afa5d:	mov    QWORD PTR [rsp+0x1d0],r11
  4afa65:	mov    QWORD PTR [rsp+0x1c8],r10
  4afa6d:	jmp    4afaa7 
  4afa6f:	nop
  4afa70:	test   r9b,r9b
  4afa73:	jne    4afe45 
  4afa79:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4afa81:	add    rcx,rdi
  4afa84:	inc    rcx
  4afa87:	inc    rdi
  4afa8a:	cmp    rcx,0x1
  4afa8e:	mov    r9,r11
  4afa91:	mov    r10,QWORD PTR [rsp+0x1c8]
  4afa99:	mov    r11,QWORD PTR [rsp+0x1d0]
  4afaa1:	je     4afdc0 
  4afaa7:	movzx  ecx,BYTE PTR [r11+rdi*1-0x1]
  4afaad:	movzx  edx,BYTE PTR [r10+rdi*1-0x1]
  4afab3:	mov    r11,r9
  4afab6:	movzx  r15d,BYTE PTR [r9+rdi*1-0x1]
  4afabc:	mov    r8,QWORD PTR [rsp+0xa0]
  4afac4:	movzx  ebp,BYTE PTR [r8+rdi*1-0x1]
  4afaca:	mov    r8,QWORD PTR [rsp+0x70]
  4afacf:	movzx  ecx,WORD PTR [r8+rcx*2]
  4afad4:	add    rcx,rsi
  4afad7:	mov    r9d,DWORD PTR [rcx+rbx*4]
  4afadb:	movsxd rbx,r9d
  4afade:	movzx  ecx,WORD PTR [r8+rdx*2]
  4afae3:	add    rcx,rsi
  4afae6:	mov    r10d,DWORD PTR [rcx+r14*4]
  4afaea:	movsxd r14,r10d
  4afaed:	movzx  ecx,WORD PTR [r8+r15*2]
  4afaf2:	add    rcx,rsi
  4afaf5:	mov    r13d,DWORD PTR [rcx+r12*4]
  4afaf9:	movsxd r12,r13d
  4afafc:	movzx  ecx,WORD PTR [r8+rbp*2]
  4afb01:	add    rcx,rsi
  4afb04:	mov    rax,QWORD PTR [rsp+0x78]
  4afb09:	mov    ebp,DWORD PTR [rcx+rax*4]
  4afb0c:	mov    eax,r10d
  4afb0f:	or     eax,r9d
  4afb12:	or     eax,r13d
  4afb15:	or     eax,ebp
  4afb17:	movsxd rax,ebp
  4afb1a:	mov    QWORD PTR [rsp+0x78],rax
  4afb1f:	jns    4afa79 
  4afb25:	test   r9d,r9d
  4afb28:	mov    rcx,QWORD PTR [rsp+0x68]
  4afb2d:	js     4afb48 
  4afb2f:	xor    r9d,r9d
  4afb32:	mov    rax,QWORD PTR [rsp+0xb8]
  4afb3a:	test   r10d,r10d
  4afb3d:	jns    4afc50 
  4afb43:	jmp    4afbdc 
  4afb48:	cmp    rcx,QWORD PTR [rsp+0x10]
  4afb4d:	jae    4b0227 
  4afb53:	mov    rax,QWORD PTR [rsp+0x1b8]
  4afb5b:	mov    rdx,QWORD PTR [rax+0x8]
  4afb5f:	mov    r8,QWORD PTR [rsp+0x98]
  4afb67:	mov    rax,rcx
  4afb6a:	mov    rcx,QWORD PTR [r8+rcx*8]
  4afb6e:	lea    r15,[rcx+0x1]
  4afb72:	mov    QWORD PTR [r8+rax*8],r15
  4afb76:	cmp    rcx,0x18
  4afb7a:	jae    4b01f1 
  4afb80:	sub    edx,DWORD PTR [rsp+0xb0]
  4afb87:	add    edx,edi
  4afb89:	mov    rax,QWORD PTR [rsp+0x1a0]
  4afb91:	mov    DWORD PTR [rax+rcx*8],r9d
  4afb95:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4afb9a:	cmp    r15,0x18
  4afb9e:	mov    rax,QWORD PTR [rsp+0xb8]
  4afba6:	jne    4afbd4 
  4afba8:	mov    r9b,0x1
  4afbab:	mov    ecx,0x1
  4afbb0:	mov    QWORD PTR [rsp+0x90],rcx
  4afbb8:	mov    QWORD PTR [rsp+0x58],0x0
  4afbc1:	mov    QWORD PTR [rsp+0xb0],0x0
  4afbcd:	test   r10d,r10d
  4afbd0:	jns    4afc50 
  4afbd2:	jmp    4afbdc 
  4afbd4:	xor    r9d,r9d
  4afbd7:	test   r10d,r10d
  4afbda:	jns    4afc50 
  4afbdc:	cmp    rax,QWORD PTR [rsp+0x10]
  4afbe1:	jae    4b0206 
  4afbe7:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4afbef:	mov    rdx,QWORD PTR [rcx+0x8]
  4afbf3:	mov    r8,QWORD PTR [rsp+0x98]
  4afbfb:	mov    rcx,QWORD PTR [r8+rax*8]
  4afbff:	lea    r15,[rcx+0x1]
  4afc03:	mov    QWORD PTR [r8+rax*8],r15
  4afc07:	cmp    rcx,0x17
  4afc0b:	ja     4b01f1 
  4afc11:	sub    edx,DWORD PTR [rsp+0x8]
  4afc15:	add    edx,edi
  4afc17:	mov    rax,QWORD PTR [rsp+0x190]
  4afc1f:	mov    DWORD PTR [rax+rcx*8],r10d
  4afc23:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4afc28:	cmp    r15,0x18
  4afc2c:	jne    4afc50 
  4afc2e:	mov    r9b,0x1
  4afc31:	mov    eax,0x1
  4afc36:	mov    QWORD PTR [rsp+0x88],rax
  4afc3e:	mov    QWORD PTR [rsp+0x8],0x0
  4afc47:	nop    WORD PTR [rax+rax*1+0x0]
  4afc50:	test   r13d,r13d
  4afc53:	mov    r10,QWORD PTR [rsp+0xc0]
  4afc5b:	jns    4afce0 
  4afc61:	mov    rax,QWORD PTR [rsp+0x1b0]
  4afc69:	cmp    rax,QWORD PTR [rsp+0x10]
  4afc6e:	jae    4b0206 
  4afc74:	mov    rcx,QWORD PTR [rsp+0x198]
  4afc7c:	mov    rdx,QWORD PTR [rcx+0x8]
  4afc80:	mov    r8,QWORD PTR [rsp+0x98]
  4afc88:	mov    rcx,QWORD PTR [r8+rax*8]
  4afc8c:	lea    r10,[rcx+0x1]
  4afc90:	mov    QWORD PTR [r8+rax*8],r10
  4afc94:	cmp    rcx,0x17
  4afc98:	ja     4b01f1 
  4afc9e:	sub    edx,DWORD PTR [rsp+0x60]
  4afca2:	add    edx,edi
  4afca4:	mov    rax,QWORD PTR [rsp+0x180]
  4afcac:	mov    DWORD PTR [rax+rcx*8],r13d
  4afcb0:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4afcb5:	cmp    r10,0x18
  4afcb9:	mov    r10,QWORD PTR [rsp+0xc0]
  4afcc1:	jne    4afce0 
  4afcc3:	mov    r9b,0x1
  4afcc6:	mov    eax,0x1
  4afccb:	mov    QWORD PTR [rsp+0x80],rax
  4afcd3:	mov    QWORD PTR [rsp+0x60],0x0
  4afcdc:	nop    DWORD PTR [rax+0x0]
  4afce0:	test   ebp,ebp
  4afce2:	jns    4afa70 
  4afce8:	cmp    r10,QWORD PTR [rsp+0x10]
  4afced:	jae    4b0222 
  4afcf3:	mov    rcx,QWORD PTR [rsp+0x188]
  4afcfb:	mov    rdx,QWORD PTR [rcx+0x8]
  4afcff:	mov    r8,QWORD PTR [rsp+0x98]
  4afd07:	mov    rcx,QWORD PTR [r8+r10*8]
  4afd0b:	mov    r15,r10
  4afd0e:	lea    r10,[rcx+0x1]
  4afd12:	mov    QWORD PTR [r8+r15*8],r10
  4afd16:	cmp    rcx,0x17
  4afd1a:	ja     4b01f1 
  4afd20:	mov    r8,QWORD PTR [rsp+0x170]
  4afd28:	add    edx,r8d
  4afd2b:	add    edx,edi
  4afd2d:	mov    r8,QWORD PTR [rsp+0x178]
  4afd35:	mov    DWORD PTR [r8+rcx*8],ebp
  4afd39:	mov    WORD PTR [r8+rcx*8+0x4],dx
  4afd3f:	cmp    r10,0x18
  4afd43:	jne    4afa70 
  4afd49:	mov    r11,QWORD PTR [rsp+0x90]
  4afd51:	mov    QWORD PTR [rsp+0x18],r11
  4afd56:	mov    rcx,QWORD PTR [rsp+0x58]
  4afd5b:	mov    QWORD PTR [rsp+0x20],rcx
  4afd60:	mov    rcx,QWORD PTR [rsp+0x8]
  4afd65:	mov    QWORD PTR [rsp+0x30],rcx
  4afd6a:	mov    r10,QWORD PTR [rsp+0x88]
  4afd72:	mov    QWORD PTR [rsp+0x28],r10
  4afd77:	mov    rdx,QWORD PTR [rsp+0x60]
  4afd7c:	mov    QWORD PTR [rsp+0x40],rdx
  4afd81:	mov    r9,QWORD PTR [rsp+0x80]
  4afd89:	mov    QWORD PTR [rsp+0x38],r9
  4afd8e:	mov    QWORD PTR [rsp+0x48],0x1
  4afd97:	mov    QWORD PTR [rsp+0x50],0x0
  4afda0:	mov    ecx,0x1
  4afda5:	mov    QWORD PTR [rsp+0xa0],rcx
  4afdad:	mov    rcx,rdx
  4afdb0:	jmp    4afe8a 
  4afdb5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afdc0:	mov    r11,QWORD PTR [rsp+0x90]
  4afdc8:	mov    QWORD PTR [rsp+0x18],r11
  4afdcd:	mov    rcx,QWORD PTR [rsp+0x58]
  4afdd2:	mov    QWORD PTR [rsp+0x20],rcx
  4afdd7:	mov    rcx,QWORD PTR [rsp+0x8]
  4afddc:	mov    QWORD PTR [rsp+0x30],rcx
  4afde1:	mov    r10,QWORD PTR [rsp+0x88]
  4afde9:	mov    QWORD PTR [rsp+0x28],r10
  4afdee:	mov    rcx,QWORD PTR [rsp+0x60]
  4afdf3:	mov    QWORD PTR [rsp+0x40],rcx
  4afdf8:	mov    r9,QWORD PTR [rsp+0x80]
  4afe00:	mov    QWORD PTR [rsp+0x38],r9
  4afe05:	mov    rdi,QWORD PTR [rsp+0x158]
  4afe0d:	jmp    4afe8a 
  4afe0f:	nop
  4afe10:	xor    edi,edi
  4afe12:	test   rdx,rdx
  4afe15:	jne    4afeee 
  4afe1b:	nop    DWORD PTR [rax+rax*1+0x0]
  4afe20:	test   r8,r8
  4afe23:	jne    4aff10 
  4afe29:	test   rcx,rcx
  4afe2c:	jne    4aff35 
  4afe32:	mov    rdx,QWORD PTR [rsp+0x50]
  4afe37:	test   rdx,rdx
  4afe3a:	jne    4aff5f 
  4afe40:	jmp    4af576 
  4afe45:	mov    r11,QWORD PTR [rsp+0x90]
  4afe4d:	mov    QWORD PTR [rsp+0x18],r11
  4afe52:	mov    rcx,QWORD PTR [rsp+0x58]
  4afe57:	mov    QWORD PTR [rsp+0x20],rcx
  4afe5c:	mov    rcx,QWORD PTR [rsp+0x8]
  4afe61:	mov    QWORD PTR [rsp+0x30],rcx
  4afe66:	mov    r10,QWORD PTR [rsp+0x88]
  4afe6e:	mov    QWORD PTR [rsp+0x28],r10
  4afe73:	mov    rcx,QWORD PTR [rsp+0x60]
  4afe78:	mov    QWORD PTR [rsp+0x40],rcx
  4afe7d:	mov    r9,QWORD PTR [rsp+0x80]
  4afe85:	mov    QWORD PTR [rsp+0x38],r9
  4afe8a:	mov    rdx,QWORD PTR [rsp+0x78]
  4afe8f:	mov    QWORD PTR [rsp+0xd8],rbx
  4afe97:	mov    QWORD PTR [rsp+0xe8],r14
  4afe9f:	mov    QWORD PTR [rsp+0xf8],r12
  4afea7:	mov    QWORD PTR [rsp+0x108],rdx
  4afeaf:	mov    esi,DWORD PTR [rsp+0xac]
  4afeb6:	mov    r12,QWORD PTR [rsp+0x148]
  4afebe:	mov    r13,QWORD PTR [rsp+0x168]
  4afec6:	mov    rbp,QWORD PTR [rsp+0x160]
  4afece:	mov    rdx,QWORD PTR [rsp+0x58]
  4afed3:	mov    r8,QWORD PTR [rsp+0x8]
  4afed8:	mov    r14,QWORD PTR [rsp+0x140]
  4afee0:	mov    rbx,QWORD PTR [rsp+0x10]
  4afee5:	test   rdx,rdx
  4afee8:	je     4afe20 
  4afeee:	mov    rax,rdx
  4afef1:	sub    rax,rdi
  4afef4:	jb     4b01bc 
  4afefa:	add    r11,rdi
  4afefd:	mov    QWORD PTR [rsp+0x18],r11
  4aff02:	mov    QWORD PTR [rsp+0x20],rax
  4aff07:	test   r8,r8
  4aff0a:	je     4afe29 
  4aff10:	mov    rax,r8
  4aff13:	mov    rdx,r8
  4aff16:	sub    rax,rdi
  4aff19:	jb     4b01bc 
  4aff1f:	add    r10,rdi
  4aff22:	mov    QWORD PTR [rsp+0x28],r10
  4aff27:	mov    QWORD PTR [rsp+0x30],rax
  4aff2c:	test   rcx,rcx
  4aff2f:	je     4afe32 
  4aff35:	mov    rax,rcx
  4aff38:	mov    rdx,rcx
  4aff3b:	sub    rax,rdi
  4aff3e:	jb     4b01bc 
  4aff44:	add    r9,rdi
  4aff47:	mov    QWORD PTR [rsp+0x38],r9
  4aff4c:	mov    QWORD PTR [rsp+0x40],rax
  4aff51:	mov    rdx,QWORD PTR [rsp+0x50]
  4aff56:	test   rdx,rdx
  4aff59:	je     4af576 
  4aff5f:	mov    rax,rdx
  4aff62:	sub    rax,rdi
  4aff65:	jb     4b01bc 
  4aff6b:	mov    rcx,QWORD PTR [rsp+0xa0]
  4aff73:	add    rcx,rdi
  4aff76:	mov    QWORD PTR [rsp+0x48],rcx
  4aff7b:	mov    QWORD PTR [rsp+0x50],rax
  4aff80:	jmp    4af576 
  4aff85:	movups xmm0,XMMWORD PTR [rsp+0xd0]
  4aff8d:	movups xmm1,XMMWORD PTR [rsp+0xe0]
  4aff95:	movups xmm2,XMMWORD PTR [rsp+0xf0]
  4aff9d:	movups xmm3,XMMWORD PTR [rsp+0x100]
  4affa5:	movups XMMWORD PTR [rsp+0x240],xmm3
  4affad:	movups XMMWORD PTR [rsp+0x230],xmm2
  4affb5:	movups XMMWORD PTR [rsp+0x220],xmm1
  4affbd:	movups XMMWORD PTR [rsp+0x210],xmm0
  4affc5:	mov    QWORD PTR [rsp+0x250],0x0
  4affd1:	xor    r12d,r12d
  4affd4:	jmp    4b006d 
  4affd9:	mov    rdi,QWORD PTR [rsp+r12*8+0x110]
  4affe1:	mov    QWORD PTR [rsp+0x1d8],rdi
  4affe9:	cmp    rdi,rbx
  4affec:	jae    4b023e 
  4afff2:	shl    rdi,0x4
  4afff6:	mov    rsi,QWORD PTR [r14+rdi*1]
  4afffa:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4affff:	mov    rcx,rdx
  4b0002:	sub    rcx,r8
  4b0005:	lea    rax,[rsp+0x130]
  4b000d:	mov    QWORD PTR [rsp+0x1e0],rax
  4b0015:	lea    rax,[rsp+0xc8]
  4b001d:	mov    QWORD PTR [rsp+0x1e8],rax
  4b0025:	lea    rax,[rsp+0x1d8]
  4b002d:	mov    QWORD PTR [rsp+0x1f0],rax
  4b0035:	mov    rdi,QWORD PTR [rsp+0x70]
  4b003a:	mov    QWORD PTR [rsp+0x1f8],rdi
  4b0042:	lea    r8,[rsp+0x1e0]
  4b004a:	lea    r9,[rip+0x1e69d7]        # 696a28 
  4b0051:	call   60f230 
  4b0056:	cs nop WORD PTR [rax+rax*1+0x0]
  4b0060:	inc    r12
  4b0063:	cmp    r12,0x4
  4b0067:	je     4b01aa 
  4b006d:	mov    rax,r12
  4b0070:	shl    rax,0x4
  4b0074:	lea    rdx,[rsp+0x210]
  4b007c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4b0080:	mov    rdx,QWORD PTR [rdx+rax*1+0x8]
  4b0085:	mov    QWORD PTR [rsp+0xc8],r12
  4b008d:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4b0092:	cmp    r8,0x40
  4b0096:	jb     4b00d0 
  4b0098:	mov    rdi,QWORD PTR [rsp+0x70]
  4b009d:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4b00a4:	add    rsi,QWORD PTR [rdi+0x270]
  4b00ab:	mov    rdi,r8
  4b00ae:	shr    rdi,0x2
  4b00b2:	cmp    rsi,rdi
  4b00b5:	ja     4b00d5 
  4b00b7:	mov    rsi,QWORD PTR [rsp+0x70]
  4b00bc:	cmp    QWORD PTR [rsi+0x298],0x0
  4b00c4:	jne    4b00d5 
  4b00c6:	jmp    4affd9 
  4b00cb:	nop    DWORD PTR [rax+rax*1+0x0]
  4b00d0:	test   r8,r8
  4b00d3:	je     4b0060 
  4b00d5:	add    rax,rsp
  4b00d8:	add    rax,0x18
  4b00dc:	mov    rsi,QWORD PTR [rax]
  4b00df:	mov    r9d,0x1
  4b00e5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4b00f0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4b00f6:	mov    rdi,QWORD PTR [rcx+0x210]
  4b00fd:	mov    r10d,DWORD PTR [rcx+0x218]
  4b0104:	sub    rdi,r10
  4b0107:	shl    rdi,0x2
  4b010b:	add    rdi,QWORD PTR [rcx+0x208]
  4b0112:	movzx  eax,WORD PTR [rcx+rax*2]
  4b0116:	add    rdi,rax
  4b0119:	movsxd rdx,DWORD PTR [rdi+rdx*4]
  4b011d:	test   rdx,rdx
  4b0120:	jns    4b0199 
  4b0122:	mov    rax,QWORD PTR [rsp+0xc8]
  4b012a:	mov    rdi,QWORD PTR [rsp+rax*8+0x110]
  4b0132:	cmp    rdi,rbx
  4b0135:	jae    4b01e1 
  4b013b:	mov    r10,rdi
  4b013e:	shl    r10,0x4
  4b0142:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4b0147:	shl    rax,0x4
  4b014b:	mov    r15,QWORD PTR [rsp+rax*1+0x20]
  4b0150:	mov    rbp,QWORD PTR [rsp+0x130]
  4b0158:	mov    r11,QWORD PTR [rsp+0x138]
  4b0160:	mov    rax,QWORD PTR [rbp+rdi*8+0x0]
  4b0165:	lea    r13,[rax+0x1]
  4b0169:	mov    QWORD PTR [rbp+rdi*8+0x0],r13
  4b016e:	cmp    rax,0x18
  4b0172:	jae    4b01cc 
  4b0174:	sub    r10d,r15d
  4b0177:	add    r10d,r9d
  4b017a:	lea    rdi,[rdi+rdi*2]
  4b017e:	shl    rdi,0x6
  4b0182:	add    r11,rdi
  4b0185:	mov    DWORD PTR [r11+rax*8],edx
  4b0189:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4b018f:	cmp    r13,0x18
  4b0193:	je     4b0060 
  4b0199:	cmp    r8,r9
  4b019c:	je     4b0060 
  4b01a2:	inc    r9
  4b01a5:	jmp    4b00f0 
  4b01aa:	add    rsp,0x258
  4b01b1:	pop    rbx
  4b01b2:	pop    r12
  4b01b4:	pop    r13
  4b01b6:	pop    r14
  4b01b8:	pop    r15
  4b01ba:	pop    rbp
  4b01bb:	ret
  4b01bc:	lea    rcx,[rip+0x1e676d]        # 696930 
  4b01c3:	mov    rsi,rdx
  4b01c6:	call   QWORD PTR [rip+0x1efab4]        # 69fc80 
  4b01cc:	lea    rdx,[rip+0x1e8aed]        # 698cc0 
  4b01d3:	mov    esi,0x18
  4b01d8:	mov    rdi,rax
  4b01db:	call   QWORD PTR [rip+0x1efa67]        # 69fc48 
  4b01e1:	lea    rdx,[rip+0x1e8a60]        # 698c48 
  4b01e8:	mov    rsi,rbx
  4b01eb:	call   QWORD PTR [rip+0x1efa57]        # 69fc48 
  4b01f1:	lea    rdx,[rip+0x1e8ac8]        # 698cc0 
  4b01f8:	mov    esi,0x18
  4b01fd:	mov    rdi,rcx
  4b0200:	call   QWORD PTR [rip+0x1efa42]        # 69fc48 
  4b0206:	mov    QWORD PTR [rsp+0x68],rax
  4b020b:	lea    rdx,[rip+0x1e8a36]        # 698c48 
  4b0212:	mov    rdi,QWORD PTR [rsp+0x68]
  4b0217:	mov    rsi,QWORD PTR [rsp+0x10]
  4b021c:	call   QWORD PTR [rip+0x1efa26]        # 69fc48 
  4b0222:	mov    QWORD PTR [rsp+0x68],r10
  4b0227:	lea    rdx,[rip+0x1e8a1a]        # 698c48 
  4b022e:	mov    rdi,QWORD PTR [rsp+0x68]
  4b0233:	mov    rsi,QWORD PTR [rsp+0x10]
  4b0238:	call   QWORD PTR [rip+0x1efa0a]        # 69fc48 
  4b023e:	lea    rdx,[rip+0x1e6703]        # 696948 
  4b0245:	mov    rsi,rbx
  4b0248:	call   QWORD PTR [rip+0x1ef9fa]        # 69fc48 
  4b024e:	lea    r8,[rip+0x1ebbbb]        # 69be10 
  4b0255:	mov    rsi,rcx
  4b0258:	mov    rdx,rax
  4b025b:	call   QWORD PTR [rip+0x1efb7f]        # 69fde0 
  4b0261:	lea    r8,[rip+0x1ebbc0]        # 69be28 
  4b0268:	mov    rsi,rcx
  4b026b:	call   QWORD PTR [rip+0x1efb6f]        # 69fde0 
