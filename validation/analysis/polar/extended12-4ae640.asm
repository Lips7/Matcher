
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ae640 :
  4ae640:	push   rbp
  4ae641:	push   r15
  4ae643:	push   r14
  4ae645:	push   r13
  4ae647:	push   r12
  4ae649:	push   rbx
  4ae64a:	sub    rsp,0x258
  4ae651:	mov    rbx,rcx
  4ae654:	mov    r14,rdx
  4ae657:	mov    QWORD PTR [rsp+0x98],r8
  4ae65f:	mov    QWORD PTR [rsp+0x130],r8
  4ae667:	mov    QWORD PTR [rsp+0x150],r9
  4ae66f:	mov    QWORD PTR [rsp+0x138],r9
  4ae677:	mov    QWORD PTR [rsp+0xd0],rdi
  4ae67f:	mov    QWORD PTR [rsp+0xd8],0x0
  4ae68b:	mov    QWORD PTR [rsp+0xe0],rdi
  4ae693:	mov    QWORD PTR [rsp+0xe8],0x0
  4ae69f:	mov    QWORD PTR [rsp+0xf0],rdi
  4ae6a7:	mov    QWORD PTR [rsp+0xf8],0x0
  4ae6b3:	mov    QWORD PTR [rsp+0x70],rdi
  4ae6b8:	mov    QWORD PTR [rsp+0x100],rdi
  4ae6c0:	mov    QWORD PTR [rsp+0x108],0x0
  4ae6cc:	pxor   xmm0,xmm0
  4ae6d0:	movdqa XMMWORD PTR [rsp+0x120],xmm0
  4ae6d9:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ae6e2:	mov    QWORD PTR [rsp+0x18],0x1
  4ae6eb:	mov    QWORD PTR [rsp+0x20],0x0
  4ae6f4:	mov    QWORD PTR [rsp+0x28],0x1
  4ae6fd:	mov    QWORD PTR [rsp+0x30],0x0
  4ae706:	mov    QWORD PTR [rsp+0x38],0x1
  4ae70f:	mov    QWORD PTR [rsp+0x40],0x0
  4ae718:	mov    QWORD PTR [rsp+0x48],0x1
  4ae721:	mov    QWORD PTR [rsp+0x50],0x0
  4ae72a:	mov    r12,rcx
  4ae72d:	shl    r12,0x4
  4ae731:	add    r12,rdx
  4ae734:	xor    r13d,r13d
  4ae737:	mov    rbp,rdx
  4ae73a:	mov    DWORD PTR [rsp+0xac],esi
  4ae741:	mov    QWORD PTR [rsp+0x148],r12
  4ae749:	mov    QWORD PTR [rsp+0x140],rdx
  4ae751:	mov    QWORD PTR [rsp+0x10],rcx
  4ae756:	test   sil,0x1
  4ae75a:	je     4ae980 
  4ae760:	mov    eax,0x4
  4ae765:	xor    r15d,r15d
  4ae768:	lea    r8,[r15*8+0x4]
  4ae770:	inc    r15
  4ae773:	neg    rax
  4ae776:	cs nop WORD PTR [rax+rax*1+0x0]
  4ae780:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ae786:	je     4ae7b3 
  4ae788:	add    r8,0x8
  4ae78c:	lea    rcx,[rax+r15*1]
  4ae790:	inc    rcx
  4ae793:	inc    r15
  4ae796:	cmp    rcx,0x1
  4ae79a:	jne    4ae780 
  4ae79c:	jmp    4aea60 
  4ae7a1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae7b0:	inc    r13
  4ae7b3:	cmp    rbp,r12
  4ae7b6:	je     4af165 
  4ae7bc:	mov    rax,rbp
  4ae7bf:	add    rbp,0x10
  4ae7c3:	mov    rcx,QWORD PTR [rax+0x8]
  4ae7c7:	lea    rdx,[rcx-0x1]
  4ae7cb:	cmp    rdx,0xffe
  4ae7d2:	ja     4ae7b0 
  4ae7d4:	mov    rdi,QWORD PTR [rax]
  4ae7d7:	cmp    BYTE PTR [rdi],0x0
  4ae7da:	js     4ae97b 
  4ae7e0:	mov    edx,ecx
  4ae7e2:	and    edx,0xfc0
  4ae7e8:	lea    r9,[rdi+rdx*1]
  4ae7ec:	test   rdx,rdx
  4ae7ef:	je     4ae842 
  4ae7f1:	xor    eax,eax
  4ae7f3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae800:	lea    r10,[rdi+rax*1]
  4ae804:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ae809:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ae80f:	por    xmm1,xmm0
  4ae813:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ae819:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ae81f:	por    xmm2,xmm0
  4ae823:	por    xmm2,xmm1
  4ae827:	pmovmskb r11d,xmm2
  4ae82c:	test   r11d,r11d
  4ae82f:	jne    4ae920 
  4ae835:	add    rax,0x40
  4ae839:	add    r10,0x40
  4ae83d:	cmp    r10,r9
  4ae840:	jne    4ae800 
  4ae842:	mov    rax,rcx
  4ae845:	and    rax,0x38
  4ae849:	movabs r11,0x8080808080808080
  4ae853:	je     4ae873 
  4ae855:	xor    r10d,r10d
  4ae858:	nop    DWORD PTR [rax+rax*1+0x0]
  4ae860:	test   QWORD PTR [r9+r10*1],r11
  4ae864:	jne    4ae8f7 
  4ae86a:	add    r10,0x8
  4ae86e:	cmp    rax,r10
  4ae871:	jne    4ae860 
  4ae873:	mov    r10d,ecx
  4ae876:	and    r10d,0x7
  4ae87a:	je     4ae7b0 
  4ae880:	cmp    BYTE PTR [r9+rax*1],0x0
  4ae885:	js     4ae8f7 
  4ae887:	cmp    r10d,0x1
  4ae88b:	je     4ae7b0 
  4ae891:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ae897:	js     4ae8f7 
  4ae899:	cmp    r10d,0x2
  4ae89d:	je     4ae7b0 
  4ae8a3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ae8a9:	js     4ae8f7 
  4ae8ab:	cmp    r10d,0x3
  4ae8af:	je     4ae7b0 
  4ae8b5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ae8bb:	js     4ae8f7 
  4ae8bd:	cmp    r10d,0x4
  4ae8c1:	je     4ae7b0 
  4ae8c7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ae8cd:	js     4ae8f7 
  4ae8cf:	cmp    r10d,0x5
  4ae8d3:	je     4ae7b0 
  4ae8d9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ae8df:	js     4ae8f7 
  4ae8e1:	cmp    r10d,0x6
  4ae8e5:	je     4ae7b0 
  4ae8eb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ae8f1:	jns    4ae7b0 
  4ae8f7:	test   rdx,rdx
  4ae8fa:	je     4ae90b 
  4ae8fc:	cmp    rdx,rcx
  4ae8ff:	je     4ae90b 
  4ae901:	cmp    BYTE PTR [r9],0xc0
  4ae905:	jl     4af441 
  4ae90b:	and    ecx,0x3f
  4ae90e:	mov    r10,r9
  4ae911:	jmp    4ae93e 
  4ae913:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae920:	test   rax,rax
  4ae923:	je     4ae93b 
  4ae925:	cmp    rcx,rax
  4ae928:	jbe    4ae935 
  4ae92a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ae92e:	jge    4ae93b 
  4ae930:	jmp    4af42e 
  4ae935:	jne    4af42e 
  4ae93b:	sub    rcx,rax
  4ae93e:	mov    QWORD PTR [rsp+r8*2+0xd0],0x0
  4ae94a:	mov    QWORD PTR [rsp+r15*8+0x108],r13
  4ae952:	inc    r13
  4ae955:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4ae95a:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4ae95f:	cmp    r15,0x5
  4ae963:	mov    eax,0x4
  4ae968:	cmovae rax,r15
  4ae96c:	cmp    r15,0x3
  4ae970:	jbe    4ae768 
  4ae976:	jmp    4aea60 
  4ae97b:	mov    r10,rdi
  4ae97e:	jmp    4ae93e 
  4ae980:	mov    edx,0x4
  4ae985:	xor    eax,eax
  4ae987:	lea    rcx,[rax*8+0x4]
  4ae98f:	inc    rax
  4ae992:	neg    rdx
  4ae995:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae9a0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4ae9a6:	je     4ae9d0 
  4ae9a8:	add    rcx,0x8
  4ae9ac:	lea    rdi,[rdx+rax*1]
  4ae9b0:	inc    rdi
  4ae9b3:	inc    rax
  4ae9b6:	cmp    rdi,0x1
  4ae9ba:	jne    4ae9a0 
  4ae9bc:	jmp    4aea60 
  4ae9c1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae9d0:	cmp    rbp,r12
  4ae9d3:	je     4af165 
  4ae9d9:	mov    r9,r13
  4ae9dc:	mov    rdi,rbp
  4ae9df:	nop
  4ae9e0:	mov    rdx,QWORD PTR [rdi+0x8]
  4ae9e4:	lea    r8,[rdx-0x1]
  4ae9e8:	cmp    r8,0xffe
  4ae9ef:	jbe    4aea10 
  4ae9f1:	add    rdi,0x10
  4ae9f5:	inc    r9
  4ae9f8:	cmp    rdi,r12
  4ae9fb:	jne    4ae9e0 
  4ae9fd:	jmp    4af165 
  4aea02:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aea10:	mov    r8,QWORD PTR [rdi]
  4aea13:	lea    r13,[r9+0x1]
  4aea17:	mov    QWORD PTR [rsp+rcx*2+0xd0],0x0
  4aea23:	mov    QWORD PTR [rsp+rax*8+0x108],r9
  4aea2b:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4aea30:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4aea35:	cmp    rax,0x5
  4aea39:	mov    edx,0x4
  4aea3e:	cmovae rdx,rax
  4aea42:	lea    rbp,[rdi+0x10]
  4aea46:	cmp    rax,0x3
  4aea4a:	jbe    4ae987 
  4aea50:	inc    r9
  4aea53:	add    rdi,0x10
  4aea57:	mov    r13,r9
  4aea5a:	mov    rbp,rdi
  4aea5d:	nop    DWORD PTR [rax]
  4aea60:	mov    r11,QWORD PTR [rsp+0x18]
  4aea65:	mov    rdx,QWORD PTR [rsp+0x20]
  4aea6a:	mov    r10,QWORD PTR [rsp+0x28]
  4aea6f:	mov    r8,QWORD PTR [rsp+0x30]
  4aea74:	mov    r9,QWORD PTR [rsp+0x38]
  4aea79:	mov    rcx,QWORD PTR [rsp+0x40]
  4aea7e:	mov    rax,QWORD PTR [rsp+0x48]
  4aea83:	mov    QWORD PTR [rsp+0xa0],rax
  4aea8b:	cmp    rdx,r8
  4aea8e:	mov    rdi,r8
  4aea91:	cmovb  rdi,rdx
  4aea95:	mov    rax,QWORD PTR [rsp+0x50]
  4aea9a:	cmp    rdi,rcx
  4aea9d:	cmovae rdi,rcx
  4aeaa1:	cmp    rdi,rax
  4aeaa4:	cmovae rdi,rax
  4aeaa8:	test   rdi,rdi
  4aeaab:	je     4aeff0 
  4aeab1:	mov    QWORD PTR [rsp+0x8],r8
  4aeab6:	mov    QWORD PTR [rsp+0x60],rcx
  4aeabb:	mov    QWORD PTR [rsp+0x160],rbp
  4aeac3:	mov    QWORD PTR [rsp+0x168],r13
  4aeacb:	mov    r15,QWORD PTR [rsp+0x110]
  4aead3:	mov    rbx,QWORD PTR [rsp+0x118]
  4aeadb:	mov    rcx,r15
  4aeade:	shl    rcx,0x4
  4aeae2:	add    rcx,r14
  4aeae5:	mov    QWORD PTR [rsp+0x1b8],rcx
  4aeaed:	mov    rcx,rbx
  4aeaf0:	shl    rcx,0x4
  4aeaf4:	add    rcx,r14
  4aeaf7:	mov    QWORD PTR [rsp+0x1a8],rcx
  4aeaff:	mov    r12,QWORD PTR [rsp+0x120]
  4aeb07:	mov    rcx,r12
  4aeb0a:	shl    rcx,0x4
  4aeb0e:	add    rcx,r14
  4aeb11:	mov    QWORD PTR [rsp+0x198],rcx
  4aeb19:	mov    r13,QWORD PTR [rsp+0x128]
  4aeb21:	mov    rcx,r13
  4aeb24:	shl    rcx,0x4
  4aeb28:	add    rcx,r14
  4aeb2b:	mov    QWORD PTR [rsp+0x188],rcx
  4aeb33:	mov    r8,rdi
  4aeb36:	mov    rdi,QWORD PTR [rsp+0x70]
  4aeb3b:	mov    rsi,QWORD PTR [rdi+0x210]
  4aeb42:	mov    ecx,DWORD PTR [rdi+0x218]
  4aeb48:	sub    rsi,rcx
  4aeb4b:	shl    rsi,0x2
  4aeb4f:	add    rsi,QWORD PTR [rdi+0x208]
  4aeb56:	mov    QWORD PTR [rsp+0x68],r15
  4aeb5b:	lea    rdi,[r15+r15*2]
  4aeb5f:	shl    rdi,0x6
  4aeb63:	mov    rcx,QWORD PTR [rsp+0x150]
  4aeb6b:	add    rdi,rcx
  4aeb6e:	mov    QWORD PTR [rsp+0x1a0],rdi
  4aeb76:	mov    QWORD PTR [rsp+0xb8],rbx
  4aeb7e:	lea    rdi,[rbx+rbx*2]
  4aeb82:	shl    rdi,0x6
  4aeb86:	add    rdi,rcx
  4aeb89:	mov    QWORD PTR [rsp+0x190],rdi
  4aeb91:	mov    QWORD PTR [rsp+0x1b0],r12
  4aeb99:	lea    rdi,[r12+r12*2]
  4aeb9d:	shl    rdi,0x6
  4aeba1:	add    rdi,rcx
  4aeba4:	mov    QWORD PTR [rsp+0x180],rdi
  4aebac:	mov    QWORD PTR [rsp+0xc0],r13
  4aebb4:	lea    rdi,[r13*2+0x0]
  4aebbc:	add    rdi,r13
  4aebbf:	shl    rdi,0x6
  4aebc3:	add    rdi,rcx
  4aebc6:	mov    QWORD PTR [rsp+0x178],rdi
  4aebce:	mov    QWORD PTR [rsp+0x158],r8
  4aebd6:	neg    r8
  4aebd9:	mov    QWORD PTR [rsp+0x1c0],r8
  4aebe1:	neg    eax
  4aebe3:	movzx  eax,ax
  4aebe6:	mov    QWORD PTR [rsp+0x170],rax
  4aebee:	mov    rbx,QWORD PTR [rsp+0xd8]
  4aebf6:	mov    r14,QWORD PTR [rsp+0xe8]
  4aebfe:	mov    r12,QWORD PTR [rsp+0xf8]
  4aec06:	mov    rcx,QWORD PTR [rsp+0x108]
  4aec0e:	mov    QWORD PTR [rsp+0x78],rcx
  4aec13:	mov    edi,0x1
  4aec18:	mov    QWORD PTR [rsp+0x80],r9
  4aec20:	mov    QWORD PTR [rsp+0x88],r10
  4aec28:	mov    QWORD PTR [rsp+0x90],r11
  4aec30:	mov    QWORD PTR [rsp+0x58],rdx
  4aec35:	mov    QWORD PTR [rsp+0xb0],rdx
  4aec3d:	mov    QWORD PTR [rsp+0x1d0],r11
  4aec45:	mov    QWORD PTR [rsp+0x1c8],r10
  4aec4d:	jmp    4aec87 
  4aec4f:	nop
  4aec50:	test   r9b,r9b
  4aec53:	jne    4af025 
  4aec59:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4aec61:	add    rcx,rdi
  4aec64:	inc    rcx
  4aec67:	inc    rdi
  4aec6a:	cmp    rcx,0x1
  4aec6e:	mov    r9,r11
  4aec71:	mov    r10,QWORD PTR [rsp+0x1c8]
  4aec79:	mov    r11,QWORD PTR [rsp+0x1d0]
  4aec81:	je     4aefa0 
  4aec87:	movzx  ecx,BYTE PTR [r11+rdi*1-0x1]
  4aec8d:	movzx  edx,BYTE PTR [r10+rdi*1-0x1]
  4aec93:	mov    r11,r9
  4aec96:	movzx  r15d,BYTE PTR [r9+rdi*1-0x1]
  4aec9c:	mov    r8,QWORD PTR [rsp+0xa0]
  4aeca4:	movzx  ebp,BYTE PTR [r8+rdi*1-0x1]
  4aecaa:	mov    r8,QWORD PTR [rsp+0x70]
  4aecaf:	movzx  ecx,WORD PTR [r8+rcx*2]
  4aecb4:	add    rcx,rsi
  4aecb7:	mov    r9d,DWORD PTR [rcx+rbx*4]
  4aecbb:	movsxd rbx,r9d
  4aecbe:	movzx  ecx,WORD PTR [r8+rdx*2]
  4aecc3:	add    rcx,rsi
  4aecc6:	mov    r10d,DWORD PTR [rcx+r14*4]
  4aecca:	movsxd r14,r10d
  4aeccd:	movzx  ecx,WORD PTR [r8+r15*2]
  4aecd2:	add    rcx,rsi
  4aecd5:	mov    r13d,DWORD PTR [rcx+r12*4]
  4aecd9:	movsxd r12,r13d
  4aecdc:	movzx  ecx,WORD PTR [r8+rbp*2]
  4aece1:	add    rcx,rsi
  4aece4:	mov    rax,QWORD PTR [rsp+0x78]
  4aece9:	mov    ebp,DWORD PTR [rcx+rax*4]
  4aecec:	mov    eax,r10d
  4aecef:	or     eax,r9d
  4aecf2:	or     eax,r13d
  4aecf5:	or     eax,ebp
  4aecf7:	movsxd rax,ebp
  4aecfa:	mov    QWORD PTR [rsp+0x78],rax
  4aecff:	jns    4aec59 
  4aed05:	test   r9d,r9d
  4aed08:	mov    rcx,QWORD PTR [rsp+0x68]
  4aed0d:	js     4aed28 
  4aed0f:	xor    r9d,r9d
  4aed12:	mov    rax,QWORD PTR [rsp+0xb8]
  4aed1a:	test   r10d,r10d
  4aed1d:	jns    4aee30 
  4aed23:	jmp    4aedbc 
  4aed28:	cmp    rcx,QWORD PTR [rsp+0x10]
  4aed2d:	jae    4af407 
  4aed33:	mov    rax,QWORD PTR [rsp+0x1b8]
  4aed3b:	mov    rdx,QWORD PTR [rax+0x8]
  4aed3f:	mov    r8,QWORD PTR [rsp+0x98]
  4aed47:	mov    rax,rcx
  4aed4a:	mov    rcx,QWORD PTR [r8+rcx*8]
  4aed4e:	lea    r15,[rcx+0x1]
  4aed52:	mov    QWORD PTR [r8+rax*8],r15
  4aed56:	cmp    rcx,0x18
  4aed5a:	jae    4af3d1 
  4aed60:	sub    edx,DWORD PTR [rsp+0xb0]
  4aed67:	add    edx,edi
  4aed69:	mov    rax,QWORD PTR [rsp+0x1a0]
  4aed71:	mov    DWORD PTR [rax+rcx*8],r9d
  4aed75:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4aed7a:	cmp    r15,0x18
  4aed7e:	mov    rax,QWORD PTR [rsp+0xb8]
  4aed86:	jne    4aedb4 
  4aed88:	mov    r9b,0x1
  4aed8b:	mov    ecx,0x1
  4aed90:	mov    QWORD PTR [rsp+0x90],rcx
  4aed98:	mov    QWORD PTR [rsp+0x58],0x0
  4aeda1:	mov    QWORD PTR [rsp+0xb0],0x0
  4aedad:	test   r10d,r10d
  4aedb0:	jns    4aee30 
  4aedb2:	jmp    4aedbc 
  4aedb4:	xor    r9d,r9d
  4aedb7:	test   r10d,r10d
  4aedba:	jns    4aee30 
  4aedbc:	cmp    rax,QWORD PTR [rsp+0x10]
  4aedc1:	jae    4af3e6 
  4aedc7:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4aedcf:	mov    rdx,QWORD PTR [rcx+0x8]
  4aedd3:	mov    r8,QWORD PTR [rsp+0x98]
  4aeddb:	mov    rcx,QWORD PTR [r8+rax*8]
  4aeddf:	lea    r15,[rcx+0x1]
  4aede3:	mov    QWORD PTR [r8+rax*8],r15
  4aede7:	cmp    rcx,0x17
  4aedeb:	ja     4af3d1 
  4aedf1:	sub    edx,DWORD PTR [rsp+0x8]
  4aedf5:	add    edx,edi
  4aedf7:	mov    rax,QWORD PTR [rsp+0x190]
  4aedff:	mov    DWORD PTR [rax+rcx*8],r10d
  4aee03:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4aee08:	cmp    r15,0x18
  4aee0c:	jne    4aee30 
  4aee0e:	mov    r9b,0x1
  4aee11:	mov    eax,0x1
  4aee16:	mov    QWORD PTR [rsp+0x88],rax
  4aee1e:	mov    QWORD PTR [rsp+0x8],0x0
  4aee27:	nop    WORD PTR [rax+rax*1+0x0]
  4aee30:	test   r13d,r13d
  4aee33:	mov    r10,QWORD PTR [rsp+0xc0]
  4aee3b:	jns    4aeec0 
  4aee41:	mov    rax,QWORD PTR [rsp+0x1b0]
  4aee49:	cmp    rax,QWORD PTR [rsp+0x10]
  4aee4e:	jae    4af3e6 
  4aee54:	mov    rcx,QWORD PTR [rsp+0x198]
  4aee5c:	mov    rdx,QWORD PTR [rcx+0x8]
  4aee60:	mov    r8,QWORD PTR [rsp+0x98]
  4aee68:	mov    rcx,QWORD PTR [r8+rax*8]
  4aee6c:	lea    r10,[rcx+0x1]
  4aee70:	mov    QWORD PTR [r8+rax*8],r10
  4aee74:	cmp    rcx,0x17
  4aee78:	ja     4af3d1 
  4aee7e:	sub    edx,DWORD PTR [rsp+0x60]
  4aee82:	add    edx,edi
  4aee84:	mov    rax,QWORD PTR [rsp+0x180]
  4aee8c:	mov    DWORD PTR [rax+rcx*8],r13d
  4aee90:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4aee95:	cmp    r10,0x18
  4aee99:	mov    r10,QWORD PTR [rsp+0xc0]
  4aeea1:	jne    4aeec0 
  4aeea3:	mov    r9b,0x1
  4aeea6:	mov    eax,0x1
  4aeeab:	mov    QWORD PTR [rsp+0x80],rax
  4aeeb3:	mov    QWORD PTR [rsp+0x60],0x0
  4aeebc:	nop    DWORD PTR [rax+0x0]
  4aeec0:	test   ebp,ebp
  4aeec2:	jns    4aec50 
  4aeec8:	cmp    r10,QWORD PTR [rsp+0x10]
  4aeecd:	jae    4af402 
  4aeed3:	mov    rcx,QWORD PTR [rsp+0x188]
  4aeedb:	mov    rdx,QWORD PTR [rcx+0x8]
  4aeedf:	mov    r8,QWORD PTR [rsp+0x98]
  4aeee7:	mov    rcx,QWORD PTR [r8+r10*8]
  4aeeeb:	mov    r15,r10
  4aeeee:	lea    r10,[rcx+0x1]
  4aeef2:	mov    QWORD PTR [r8+r15*8],r10
  4aeef6:	cmp    rcx,0x17
  4aeefa:	ja     4af3d1 
  4aef00:	mov    r8,QWORD PTR [rsp+0x170]
  4aef08:	add    edx,r8d
  4aef0b:	add    edx,edi
  4aef0d:	mov    r8,QWORD PTR [rsp+0x178]
  4aef15:	mov    DWORD PTR [r8+rcx*8],ebp
  4aef19:	mov    WORD PTR [r8+rcx*8+0x4],dx
  4aef1f:	cmp    r10,0x18
  4aef23:	jne    4aec50 
  4aef29:	mov    r11,QWORD PTR [rsp+0x90]
  4aef31:	mov    QWORD PTR [rsp+0x18],r11
  4aef36:	mov    rcx,QWORD PTR [rsp+0x58]
  4aef3b:	mov    QWORD PTR [rsp+0x20],rcx
  4aef40:	mov    rcx,QWORD PTR [rsp+0x8]
  4aef45:	mov    QWORD PTR [rsp+0x30],rcx
  4aef4a:	mov    r10,QWORD PTR [rsp+0x88]
  4aef52:	mov    QWORD PTR [rsp+0x28],r10
  4aef57:	mov    rdx,QWORD PTR [rsp+0x60]
  4aef5c:	mov    QWORD PTR [rsp+0x40],rdx
  4aef61:	mov    r9,QWORD PTR [rsp+0x80]
  4aef69:	mov    QWORD PTR [rsp+0x38],r9
  4aef6e:	mov    QWORD PTR [rsp+0x48],0x1
  4aef77:	mov    QWORD PTR [rsp+0x50],0x0
  4aef80:	mov    ecx,0x1
  4aef85:	mov    QWORD PTR [rsp+0xa0],rcx
  4aef8d:	mov    rcx,rdx
  4aef90:	jmp    4af06a 
  4aef95:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aefa0:	mov    r11,QWORD PTR [rsp+0x90]
  4aefa8:	mov    QWORD PTR [rsp+0x18],r11
  4aefad:	mov    rcx,QWORD PTR [rsp+0x58]
  4aefb2:	mov    QWORD PTR [rsp+0x20],rcx
  4aefb7:	mov    rcx,QWORD PTR [rsp+0x8]
  4aefbc:	mov    QWORD PTR [rsp+0x30],rcx
  4aefc1:	mov    r10,QWORD PTR [rsp+0x88]
  4aefc9:	mov    QWORD PTR [rsp+0x28],r10
  4aefce:	mov    rcx,QWORD PTR [rsp+0x60]
  4aefd3:	mov    QWORD PTR [rsp+0x40],rcx
  4aefd8:	mov    r9,QWORD PTR [rsp+0x80]
  4aefe0:	mov    QWORD PTR [rsp+0x38],r9
  4aefe5:	mov    rdi,QWORD PTR [rsp+0x158]
  4aefed:	jmp    4af06a 
  4aefef:	nop
  4aeff0:	xor    edi,edi
  4aeff2:	test   rdx,rdx
  4aeff5:	jne    4af0ce 
  4aeffb:	nop    DWORD PTR [rax+rax*1+0x0]
  4af000:	test   r8,r8
  4af003:	jne    4af0f0 
  4af009:	test   rcx,rcx
  4af00c:	jne    4af115 
  4af012:	mov    rdx,QWORD PTR [rsp+0x50]
  4af017:	test   rdx,rdx
  4af01a:	jne    4af13f 
  4af020:	jmp    4ae756 
  4af025:	mov    r11,QWORD PTR [rsp+0x90]
  4af02d:	mov    QWORD PTR [rsp+0x18],r11
  4af032:	mov    rcx,QWORD PTR [rsp+0x58]
  4af037:	mov    QWORD PTR [rsp+0x20],rcx
  4af03c:	mov    rcx,QWORD PTR [rsp+0x8]
  4af041:	mov    QWORD PTR [rsp+0x30],rcx
  4af046:	mov    r10,QWORD PTR [rsp+0x88]
  4af04e:	mov    QWORD PTR [rsp+0x28],r10
  4af053:	mov    rcx,QWORD PTR [rsp+0x60]
  4af058:	mov    QWORD PTR [rsp+0x40],rcx
  4af05d:	mov    r9,QWORD PTR [rsp+0x80]
  4af065:	mov    QWORD PTR [rsp+0x38],r9
  4af06a:	mov    rdx,QWORD PTR [rsp+0x78]
  4af06f:	mov    QWORD PTR [rsp+0xd8],rbx
  4af077:	mov    QWORD PTR [rsp+0xe8],r14
  4af07f:	mov    QWORD PTR [rsp+0xf8],r12
  4af087:	mov    QWORD PTR [rsp+0x108],rdx
  4af08f:	mov    esi,DWORD PTR [rsp+0xac]
  4af096:	mov    r12,QWORD PTR [rsp+0x148]
  4af09e:	mov    r13,QWORD PTR [rsp+0x168]
  4af0a6:	mov    rbp,QWORD PTR [rsp+0x160]
  4af0ae:	mov    rdx,QWORD PTR [rsp+0x58]
  4af0b3:	mov    r8,QWORD PTR [rsp+0x8]
  4af0b8:	mov    r14,QWORD PTR [rsp+0x140]
  4af0c0:	mov    rbx,QWORD PTR [rsp+0x10]
  4af0c5:	test   rdx,rdx
  4af0c8:	je     4af000 
  4af0ce:	mov    rax,rdx
  4af0d1:	sub    rax,rdi
  4af0d4:	jb     4af39c 
  4af0da:	add    r11,rdi
  4af0dd:	mov    QWORD PTR [rsp+0x18],r11
  4af0e2:	mov    QWORD PTR [rsp+0x20],rax
  4af0e7:	test   r8,r8
  4af0ea:	je     4af009 
  4af0f0:	mov    rax,r8
  4af0f3:	mov    rdx,r8
  4af0f6:	sub    rax,rdi
  4af0f9:	jb     4af39c 
  4af0ff:	add    r10,rdi
  4af102:	mov    QWORD PTR [rsp+0x28],r10
  4af107:	mov    QWORD PTR [rsp+0x30],rax
  4af10c:	test   rcx,rcx
  4af10f:	je     4af012 
  4af115:	mov    rax,rcx
  4af118:	mov    rdx,rcx
  4af11b:	sub    rax,rdi
  4af11e:	jb     4af39c 
  4af124:	add    r9,rdi
  4af127:	mov    QWORD PTR [rsp+0x38],r9
  4af12c:	mov    QWORD PTR [rsp+0x40],rax
  4af131:	mov    rdx,QWORD PTR [rsp+0x50]
  4af136:	test   rdx,rdx
  4af139:	je     4ae756 
  4af13f:	mov    rax,rdx
  4af142:	sub    rax,rdi
  4af145:	jb     4af39c 
  4af14b:	mov    rcx,QWORD PTR [rsp+0xa0]
  4af153:	add    rcx,rdi
  4af156:	mov    QWORD PTR [rsp+0x48],rcx
  4af15b:	mov    QWORD PTR [rsp+0x50],rax
  4af160:	jmp    4ae756 
  4af165:	movups xmm0,XMMWORD PTR [rsp+0xd0]
  4af16d:	movups xmm1,XMMWORD PTR [rsp+0xe0]
  4af175:	movups xmm2,XMMWORD PTR [rsp+0xf0]
  4af17d:	movups xmm3,XMMWORD PTR [rsp+0x100]
  4af185:	movups XMMWORD PTR [rsp+0x240],xmm3
  4af18d:	movups XMMWORD PTR [rsp+0x230],xmm2
  4af195:	movups XMMWORD PTR [rsp+0x220],xmm1
  4af19d:	movups XMMWORD PTR [rsp+0x210],xmm0
  4af1a5:	mov    QWORD PTR [rsp+0x250],0x0
  4af1b1:	xor    r12d,r12d
  4af1b4:	jmp    4af24d 
  4af1b9:	mov    rdi,QWORD PTR [rsp+r12*8+0x110]
  4af1c1:	mov    QWORD PTR [rsp+0x1d8],rdi
  4af1c9:	cmp    rdi,rbx
  4af1cc:	jae    4af41e 
  4af1d2:	shl    rdi,0x4
  4af1d6:	mov    rsi,QWORD PTR [r14+rdi*1]
  4af1da:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4af1df:	mov    rcx,rdx
  4af1e2:	sub    rcx,r8
  4af1e5:	lea    rax,[rsp+0x130]
  4af1ed:	mov    QWORD PTR [rsp+0x1e0],rax
  4af1f5:	lea    rax,[rsp+0xc8]
  4af1fd:	mov    QWORD PTR [rsp+0x1e8],rax
  4af205:	lea    rax,[rsp+0x1d8]
  4af20d:	mov    QWORD PTR [rsp+0x1f0],rax
  4af215:	mov    rdi,QWORD PTR [rsp+0x70]
  4af21a:	mov    QWORD PTR [rsp+0x1f8],rdi
  4af222:	lea    r8,[rsp+0x1e0]
  4af22a:	lea    r9,[rip+0x1e77cf]        # 696a00 
  4af231:	call   60f230 
  4af236:	cs nop WORD PTR [rax+rax*1+0x0]
  4af240:	inc    r12
  4af243:	cmp    r12,0x4
  4af247:	je     4af38a 
  4af24d:	mov    rax,r12
  4af250:	shl    rax,0x4
  4af254:	lea    rdx,[rsp+0x210]
  4af25c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4af260:	mov    rdx,QWORD PTR [rdx+rax*1+0x8]
  4af265:	mov    QWORD PTR [rsp+0xc8],r12
  4af26d:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4af272:	cmp    r8,0x40
  4af276:	jb     4af2b0 
  4af278:	mov    rdi,QWORD PTR [rsp+0x70]
  4af27d:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4af284:	add    rsi,QWORD PTR [rdi+0x270]
  4af28b:	mov    rdi,r8
  4af28e:	shr    rdi,0x2
  4af292:	cmp    rsi,rdi
  4af295:	ja     4af2b5 
  4af297:	mov    rsi,QWORD PTR [rsp+0x70]
  4af29c:	cmp    QWORD PTR [rsi+0x298],0x0
  4af2a4:	jne    4af2b5 
  4af2a6:	jmp    4af1b9 
  4af2ab:	nop    DWORD PTR [rax+rax*1+0x0]
  4af2b0:	test   r8,r8
  4af2b3:	je     4af240 
  4af2b5:	add    rax,rsp
  4af2b8:	add    rax,0x18
  4af2bc:	mov    rsi,QWORD PTR [rax]
  4af2bf:	mov    r9d,0x1
  4af2c5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af2d0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4af2d6:	mov    rdi,QWORD PTR [rcx+0x210]
  4af2dd:	mov    r10d,DWORD PTR [rcx+0x218]
  4af2e4:	sub    rdi,r10
  4af2e7:	shl    rdi,0x2
  4af2eb:	add    rdi,QWORD PTR [rcx+0x208]
  4af2f2:	movzx  eax,WORD PTR [rcx+rax*2]
  4af2f6:	add    rdi,rax
  4af2f9:	movsxd rdx,DWORD PTR [rdi+rdx*4]
  4af2fd:	test   rdx,rdx
  4af300:	jns    4af379 
  4af302:	mov    rax,QWORD PTR [rsp+0xc8]
  4af30a:	mov    rdi,QWORD PTR [rsp+rax*8+0x110]
  4af312:	cmp    rdi,rbx
  4af315:	jae    4af3c1 
  4af31b:	mov    r10,rdi
  4af31e:	shl    r10,0x4
  4af322:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4af327:	shl    rax,0x4
  4af32b:	mov    r15,QWORD PTR [rsp+rax*1+0x20]
  4af330:	mov    rbp,QWORD PTR [rsp+0x130]
  4af338:	mov    r11,QWORD PTR [rsp+0x138]
  4af340:	mov    rax,QWORD PTR [rbp+rdi*8+0x0]
  4af345:	lea    r13,[rax+0x1]
  4af349:	mov    QWORD PTR [rbp+rdi*8+0x0],r13
  4af34e:	cmp    rax,0x18
  4af352:	jae    4af3ac 
  4af354:	sub    r10d,r15d
  4af357:	add    r10d,r9d
  4af35a:	lea    rdi,[rdi+rdi*2]
  4af35e:	shl    rdi,0x6
  4af362:	add    r11,rdi
  4af365:	mov    DWORD PTR [r11+rax*8],edx
  4af369:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4af36f:	cmp    r13,0x18
  4af373:	je     4af240 
  4af379:	cmp    r8,r9
  4af37c:	je     4af240 
  4af382:	inc    r9
  4af385:	jmp    4af2d0 
  4af38a:	add    rsp,0x258
  4af391:	pop    rbx
  4af392:	pop    r12
  4af394:	pop    r13
  4af396:	pop    r14
  4af398:	pop    r15
  4af39a:	pop    rbp
  4af39b:	ret
  4af39c:	lea    rcx,[rip+0x1e758d]        # 696930 
  4af3a3:	mov    rsi,rdx
  4af3a6:	call   QWORD PTR [rip+0x1f08d4]        # 69fc80 
  4af3ac:	lea    rdx,[rip+0x1e990d]        # 698cc0 
  4af3b3:	mov    esi,0x18
  4af3b8:	mov    rdi,rax
  4af3bb:	call   QWORD PTR [rip+0x1f0887]        # 69fc48 
  4af3c1:	lea    rdx,[rip+0x1e9880]        # 698c48 
  4af3c8:	mov    rsi,rbx
  4af3cb:	call   QWORD PTR [rip+0x1f0877]        # 69fc48 
  4af3d1:	lea    rdx,[rip+0x1e98e8]        # 698cc0 
  4af3d8:	mov    esi,0x18
  4af3dd:	mov    rdi,rcx
  4af3e0:	call   QWORD PTR [rip+0x1f0862]        # 69fc48 
  4af3e6:	mov    QWORD PTR [rsp+0x68],rax
  4af3eb:	lea    rdx,[rip+0x1e9856]        # 698c48 
  4af3f2:	mov    rdi,QWORD PTR [rsp+0x68]
  4af3f7:	mov    rsi,QWORD PTR [rsp+0x10]
  4af3fc:	call   QWORD PTR [rip+0x1f0846]        # 69fc48 
  4af402:	mov    QWORD PTR [rsp+0x68],r10
  4af407:	lea    rdx,[rip+0x1e983a]        # 698c48 
  4af40e:	mov    rdi,QWORD PTR [rsp+0x68]
  4af413:	mov    rsi,QWORD PTR [rsp+0x10]
  4af418:	call   QWORD PTR [rip+0x1f082a]        # 69fc48 
  4af41e:	lea    rdx,[rip+0x1e7523]        # 696948 
  4af425:	mov    rsi,rbx
  4af428:	call   QWORD PTR [rip+0x1f081a]        # 69fc48 
  4af42e:	lea    r8,[rip+0x1ec9db]        # 69be10 
  4af435:	mov    rsi,rcx
  4af438:	mov    rdx,rax
  4af43b:	call   QWORD PTR [rip+0x1f099f]        # 69fde0 
  4af441:	lea    r8,[rip+0x1ec9e0]        # 69be28 
  4af448:	mov    rsi,rcx
  4af44b:	call   QWORD PTR [rip+0x1f098f]        # 69fde0 
