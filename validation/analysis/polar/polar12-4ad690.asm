
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ad690 :
  4ad690:	push   rbp
  4ad691:	push   r15
  4ad693:	push   r14
  4ad695:	push   r13
  4ad697:	push   r12
  4ad699:	push   rbx
  4ad69a:	sub    rsp,0x248
  4ad6a1:	mov    rbx,rcx
  4ad6a4:	mov    r14,rdx
  4ad6a7:	mov    QWORD PTR [rsp+0x80],r8
  4ad6af:	mov    QWORD PTR [rsp+0x128],r8
  4ad6b7:	mov    QWORD PTR [rsp+0x138],r9
  4ad6bf:	mov    QWORD PTR [rsp+0x130],r9
  4ad6c7:	mov    QWORD PTR [rsp+0xc0],rdi
  4ad6cf:	mov    DWORD PTR [rsp+0xc8],0x0
  4ad6da:	mov    QWORD PTR [rsp+0xd0],rdi
  4ad6e2:	mov    DWORD PTR [rsp+0xd8],0x0
  4ad6ed:	mov    QWORD PTR [rsp+0xe0],rdi
  4ad6f5:	mov    DWORD PTR [rsp+0xe8],0x0
  4ad700:	mov    QWORD PTR [rsp+0x68],rdi
  4ad705:	mov    QWORD PTR [rsp+0xf0],rdi
  4ad70d:	mov    DWORD PTR [rsp+0xf8],0x0
  4ad718:	pxor   xmm0,xmm0
  4ad71c:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ad725:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4ad72e:	mov    QWORD PTR [rsp+0x8],0x1
  4ad737:	mov    QWORD PTR [rsp+0x10],0x0
  4ad740:	mov    QWORD PTR [rsp+0x18],0x1
  4ad749:	mov    QWORD PTR [rsp+0x20],0x0
  4ad752:	mov    QWORD PTR [rsp+0x28],0x1
  4ad75b:	mov    QWORD PTR [rsp+0x30],0x0
  4ad764:	mov    QWORD PTR [rsp+0x38],0x1
  4ad76d:	mov    QWORD PTR [rsp+0x40],0x0
  4ad776:	mov    r11,rcx
  4ad779:	shl    r11,0x4
  4ad77d:	add    r11,rdx
  4ad780:	xor    ebp,ebp
  4ad782:	mov    r9,rdx
  4ad785:	mov    QWORD PTR [rsp+0x88],r11
  4ad78d:	mov    QWORD PTR [rsp+0xb0],rdx
  4ad795:	mov    DWORD PTR [rsp+0xa4],esi
  4ad79c:	test   sil,0x1
  4ad7a0:	je     4ad9e0 
  4ad7a6:	mov    eax,0x4
  4ad7ab:	xor    r12d,r12d
  4ad7ae:	lea    r8,[r12*8+0x4]
  4ad7b6:	inc    r12
  4ad7b9:	neg    rax
  4ad7bc:	nop    DWORD PTR [rax+0x0]
  4ad7c0:	cmp    QWORD PTR [rsp+r8*2+0x8],0x0
  4ad7c6:	je     4ad7f0 
  4ad7c8:	add    r8,0x8
  4ad7cc:	lea    rcx,[rax+r12*1]
  4ad7d0:	inc    rcx
  4ad7d3:	inc    r12
  4ad7d6:	cmp    rcx,0x1
  4ad7da:	jne    4ad7c0 
  4ad7dc:	jmp    4adac3 
  4ad7e1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad7f0:	cmp    r9,r11
  4ad7f3:	jne    4ad80f 
  4ad7f5:	jmp    4ae19b 
  4ad7fa:	nop    WORD PTR [rax+rax*1+0x0]
  4ad800:	inc    rbp
  4ad803:	mov    r9,r15
  4ad806:	cmp    r15,r11
  4ad809:	je     4ae19b 
  4ad80f:	lea    r15,[r9+0x10]
  4ad813:	mov    rcx,QWORD PTR [r9+0x8]
  4ad817:	lea    rdx,[rcx-0x1]
  4ad81b:	cmp    rdx,0xffe
  4ad822:	ja     4ad800 
  4ad824:	mov    rdi,QWORD PTR [r9]
  4ad827:	cmp    BYTE PTR [rdi],0x0
  4ad82a:	js     4ad9d5 
  4ad830:	mov    edx,ecx
  4ad832:	and    edx,0xfc0
  4ad838:	lea    r9,[rdi+rdx*1]
  4ad83c:	test   rdx,rdx
  4ad83f:	je     4ad892 
  4ad841:	xor    eax,eax
  4ad843:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad850:	lea    r10,[rdi+rax*1]
  4ad854:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ad859:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ad85f:	por    xmm1,xmm0
  4ad863:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ad869:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ad86f:	por    xmm2,xmm0
  4ad873:	por    xmm2,xmm1
  4ad877:	pmovmskb r11d,xmm2
  4ad87c:	test   r11d,r11d
  4ad87f:	jne    4ad970 
  4ad885:	add    rax,0x40
  4ad889:	add    r10,0x40
  4ad88d:	cmp    r10,r9
  4ad890:	jne    4ad850 
  4ad892:	mov    rax,rcx
  4ad895:	and    rax,0x38
  4ad899:	mov    r11,QWORD PTR [rsp+0x88]
  4ad8a1:	je     4ad8cd 
  4ad8a3:	xor    r10d,r10d
  4ad8a6:	cs nop WORD PTR [rax+rax*1+0x0]
  4ad8b0:	movabs r13,0x8080808080808080
  4ad8ba:	test   QWORD PTR [r9+r10*1],r13
  4ad8be:	jne    4ad951 
  4ad8c4:	add    r10,0x8
  4ad8c8:	cmp    rax,r10
  4ad8cb:	jne    4ad8b0 
  4ad8cd:	mov    r10d,ecx
  4ad8d0:	and    r10d,0x7
  4ad8d4:	je     4ad800 
  4ad8da:	cmp    BYTE PTR [r9+rax*1],0x0
  4ad8df:	js     4ad951 
  4ad8e1:	cmp    r10d,0x1
  4ad8e5:	je     4ad800 
  4ad8eb:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ad8f1:	js     4ad951 
  4ad8f3:	cmp    r10d,0x2
  4ad8f7:	je     4ad800 
  4ad8fd:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ad903:	js     4ad951 
  4ad905:	cmp    r10d,0x3
  4ad909:	je     4ad800 
  4ad90f:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ad915:	js     4ad951 
  4ad917:	cmp    r10d,0x4
  4ad91b:	je     4ad800 
  4ad921:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ad927:	js     4ad951 
  4ad929:	cmp    r10d,0x5
  4ad92d:	je     4ad800 
  4ad933:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ad939:	js     4ad951 
  4ad93b:	cmp    r10d,0x6
  4ad93f:	je     4ad800 
  4ad945:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ad94b:	jns    4ad800 
  4ad951:	test   rdx,rdx
  4ad954:	je     4ad965 
  4ad956:	cmp    rdx,rcx
  4ad959:	je     4ad965 
  4ad95b:	cmp    BYTE PTR [r9],0xc0
  4ad95f:	jl     4ae46c 
  4ad965:	and    ecx,0x3f
  4ad968:	mov    r10,r9
  4ad96b:	mov    r9,r15
  4ad96e:	jmp    4ad999 
  4ad970:	test   rax,rax
  4ad973:	mov    r11,QWORD PTR [rsp+0x88]
  4ad97b:	mov    r9,r15
  4ad97e:	je     4ad996 
  4ad980:	cmp    rcx,rax
  4ad983:	jbe    4ad990 
  4ad985:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ad989:	jge    4ad996 
  4ad98b:	jmp    4ae459 
  4ad990:	jne    4ae459 
  4ad996:	sub    rcx,rax
  4ad999:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ad9a5:	mov    QWORD PTR [rsp+r12*8+0xf8],rbp
  4ad9ad:	inc    rbp
  4ad9b0:	mov    QWORD PTR [rsp+r8*2],r10
  4ad9b4:	mov    QWORD PTR [rsp+r8*2+0x8],rcx
  4ad9b9:	cmp    r12,0x5
  4ad9bd:	mov    eax,0x4
  4ad9c2:	cmovae rax,r12
  4ad9c6:	cmp    r12,0x3
  4ad9ca:	jbe    4ad7ae 
  4ad9d0:	jmp    4adac3 
  4ad9d5:	mov    r10,rdi
  4ad9d8:	jmp    4ad96b 
  4ad9da:	nop    WORD PTR [rax+rax*1+0x0]
  4ad9e0:	mov    r8,r9
  4ad9e3:	mov    edx,0x4
  4ad9e8:	xor    eax,eax
  4ad9ea:	lea    rcx,[rax*8+0x4]
  4ad9f2:	inc    rax
  4ad9f5:	neg    rdx
  4ad9f8:	nop    DWORD PTR [rax+rax*1+0x0]
  4ada00:	cmp    QWORD PTR [rsp+rcx*2+0x8],0x0
  4ada06:	je     4ada30 
  4ada08:	add    rcx,0x8
  4ada0c:	lea    rdi,[rdx+rax*1]
  4ada10:	inc    rdi
  4ada13:	inc    rax
  4ada16:	cmp    rdi,0x1
  4ada1a:	jne    4ada00 
  4ada1c:	jmp    4adac0 
  4ada21:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ada30:	cmp    r8,r11
  4ada33:	je     4ae19b 
  4ada39:	mov    r9,rbp
  4ada3c:	mov    rdi,r8
  4ada3f:	nop
  4ada40:	mov    rdx,QWORD PTR [rdi+0x8]
  4ada44:	lea    r8,[rdx-0x1]
  4ada48:	cmp    r8,0xffe
  4ada4f:	jbe    4ada70 
  4ada51:	add    rdi,0x10
  4ada55:	inc    r9
  4ada58:	cmp    rdi,r11
  4ada5b:	jne    4ada40 
  4ada5d:	jmp    4ae19b 
  4ada62:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ada70:	mov    r8,QWORD PTR [rdi]
  4ada73:	lea    rbp,[r9+0x1]
  4ada77:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4ada82:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4ada8a:	mov    QWORD PTR [rsp+rcx*2],r8
  4ada8e:	mov    QWORD PTR [rsp+rcx*2+0x8],rdx
  4ada93:	cmp    rax,0x5
  4ada97:	mov    edx,0x4
  4ada9c:	cmovae rdx,rax
  4adaa0:	lea    r8,[rdi+0x10]
  4adaa4:	cmp    rax,0x3
  4adaa8:	jbe    4ad9ea 
  4adaae:	inc    r9
  4adab1:	add    rdi,0x10
  4adab5:	mov    rbp,r9
  4adab8:	mov    r9,rdi
  4adabb:	jmp    4adac3 
  4adabd:	nop    DWORD PTR [rax]
  4adac0:	mov    r9,r8
  4adac3:	mov    r12,QWORD PTR [rsp+0x8]
  4adac8:	mov    rdx,QWORD PTR [rsp+0x10]
  4adacd:	mov    r8,QWORD PTR [rsp+0x18]
  4adad2:	mov    r15,QWORD PTR [rsp+0x20]
  4adad7:	mov    rcx,QWORD PTR [rsp+0x28]
  4adadc:	mov    r10,QWORD PTR [rsp+0x30]
  4adae1:	mov    rax,QWORD PTR [rsp+0x38]
  4adae6:	mov    QWORD PTR [rsp+0x98],rax
  4adaee:	cmp    rdx,r15
  4adaf1:	mov    r13,r15
  4adaf4:	cmovb  r13,rdx
  4adaf8:	mov    rax,QWORD PTR [rsp+0x40]
  4adafd:	cmp    r13,r10
  4adb00:	cmovae r13,r10
  4adb04:	cmp    r13,rax
  4adb07:	cmovae r13,rax
  4adb0b:	test   r13,r13
  4adb0e:	je     4ae040 
  4adb14:	mov    QWORD PTR [rsp+0x60],r15
  4adb19:	mov    QWORD PTR [rsp+0x58],r10
  4adb1e:	mov    QWORD PTR [rsp+0x148],r9
  4adb26:	mov    QWORD PTR [rsp+0x150],rbp
  4adb2e:	mov    r10,QWORD PTR [rsp+0x100]
  4adb36:	mov    r11,QWORD PTR [rsp+0x108]
  4adb3e:	mov    rsi,r10
  4adb41:	shl    rsi,0x4
  4adb45:	add    rsi,r14
  4adb48:	mov    QWORD PTR [rsp+0x1a0],rsi
  4adb50:	mov    rsi,r11
  4adb53:	shl    rsi,0x4
  4adb57:	add    rsi,r14
  4adb5a:	mov    QWORD PTR [rsp+0x198],rsi
  4adb62:	mov    r15,QWORD PTR [rsp+0x110]
  4adb6a:	mov    rsi,r15
  4adb6d:	shl    rsi,0x4
  4adb71:	add    rsi,r14
  4adb74:	mov    QWORD PTR [rsp+0x180],rsi
  4adb7c:	mov    rbp,QWORD PTR [rsp+0x118]
  4adb84:	mov    rsi,rbp
  4adb87:	shl    rsi,0x4
  4adb8b:	add    rsi,r14
  4adb8e:	mov    QWORD PTR [rsp+0x170],rsi
  4adb96:	mov    rdi,QWORD PTR [rsp+0x68]
  4adb9b:	mov    rsi,QWORD PTR [rdi+0x210]
  4adba2:	mov    r9,rcx
  4adba5:	mov    ecx,DWORD PTR [rdi+0x218]
  4adbab:	sub    rsi,rcx
  4adbae:	shl    rsi,0x2
  4adbb2:	add    rsi,QWORD PTR [rdi+0x208]
  4adbb9:	mov    QWORD PTR [rsp+0x48],r10
  4adbbe:	lea    rdi,[r10+r10*2]
  4adbc2:	shl    rdi,0x6
  4adbc6:	mov    rcx,QWORD PTR [rsp+0x138]
  4adbce:	add    rdi,rcx
  4adbd1:	mov    QWORD PTR [rsp+0x190],rdi
  4adbd9:	mov    QWORD PTR [rsp+0x90],r11
  4adbe1:	lea    rdi,[r11+r11*2]
  4adbe5:	shl    rdi,0x6
  4adbe9:	add    rdi,rcx
  4adbec:	mov    QWORD PTR [rsp+0x178],rdi
  4adbf4:	lea    rdi,[r15+r15*2]
  4adbf8:	shl    rdi,0x6
  4adbfc:	add    rdi,rcx
  4adbff:	mov    QWORD PTR [rsp+0x168],rdi
  4adc07:	mov    QWORD PTR [rsp+0x188],rbp
  4adc0f:	lea    rdi,[rbp*2+0x0]
  4adc17:	add    rdi,rbp
  4adc1a:	shl    rdi,0x6
  4adc1e:	add    rdi,rcx
  4adc21:	mov    QWORD PTR [rsp+0x160],rdi
  4adc29:	mov    QWORD PTR [rsp+0x140],r13
  4adc31:	neg    r13
  4adc34:	mov    QWORD PTR [rsp+0x1a8],r13
  4adc3c:	neg    eax
  4adc3e:	movzx  eax,ax
  4adc41:	mov    QWORD PTR [rsp+0x158],rax
  4adc49:	mov    rcx,rdx
  4adc4c:	mov    r10,r8
  4adc4f:	mov    r8d,DWORD PTR [rsp+0xc8]
  4adc57:	mov    r13,r12
  4adc5a:	mov    r12d,DWORD PTR [rsp+0xd8]
  4adc62:	mov    r11d,DWORD PTR [rsp+0xe8]
  4adc6a:	mov    eax,DWORD PTR [rsp+0xf8]
  4adc71:	mov    edi,0x1
  4adc76:	mov    QWORD PTR [rsp+0x1c0],r9
  4adc7e:	mov    QWORD PTR [rsp+0x70],r9
  4adc83:	mov    QWORD PTR [rsp+0x1b8],r10
  4adc8b:	mov    QWORD PTR [rsp+0x78],r10
  4adc90:	mov    QWORD PTR [rsp+0x1b0],r13
  4adc98:	mov    rdx,r13
  4adc9b:	mov    QWORD PTR [rsp+0x50],rcx
  4adca0:	mov    QWORD PTR [rsp+0xa8],rcx
  4adca8:	jmp    4adcd4 
  4adcaa:	nop    WORD PTR [rax+rax*1+0x0]
  4adcb0:	test   bpl,bpl
  4adcb3:	jne    4ae075 
  4adcb9:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4adcc1:	add    rcx,rdi
  4adcc4:	inc    rcx
  4adcc7:	inc    rdi
  4adcca:	cmp    rcx,0x1
  4adcce:	je     4adff0 
  4adcd4:	mov    rcx,QWORD PTR [rsp+0x1b0]
  4adcdc:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4adce1:	mov    r9,QWORD PTR [rsp+0x1b8]
  4adce9:	movzx  r9d,BYTE PTR [r9+rdi*1-0x1]
  4adcef:	mov    r10,QWORD PTR [rsp+0x1c0]
  4adcf7:	movzx  r13d,BYTE PTR [r10+rdi*1-0x1]
  4adcfd:	mov    r10,QWORD PTR [rsp+0x98]
  4add05:	movzx  ebp,BYTE PTR [r10+rdi*1-0x1]
  4add0b:	mov    r10,QWORD PTR [rsp+0x68]
  4add10:	movzx  ecx,WORD PTR [r10+rcx*2]
  4add15:	movsxd r8,r8d
  4add18:	add    rcx,rsi
  4add1b:	mov    r8d,DWORD PTR [rcx+r8*4]
  4add1f:	movzx  ecx,WORD PTR [r10+r9*2]
  4add24:	movsxd r9,r12d
  4add27:	add    rcx,rsi
  4add2a:	mov    r12d,DWORD PTR [rcx+r9*4]
  4add2e:	movzx  ecx,WORD PTR [r10+r13*2]
  4add33:	movsxd r9,r11d
  4add36:	add    rcx,rsi
  4add39:	mov    r11d,DWORD PTR [rcx+r9*4]
  4add3d:	movzx  ecx,WORD PTR [r10+rbp*2]
  4add42:	cdqe
  4add44:	add    rcx,rsi
  4add47:	mov    eax,DWORD PTR [rcx+rax*4]
  4add4a:	mov    ecx,r12d
  4add4d:	or     ecx,r8d
  4add50:	or     ecx,r11d
  4add53:	or     ecx,eax
  4add55:	jns    4adcb9 
  4add5b:	test   r8d,r8d
  4add5e:	mov    rcx,QWORD PTR [rsp+0x90]
  4add66:	js     4add78 
  4add68:	xor    ebp,ebp
  4add6a:	test   r12d,r12d
  4add6d:	jns    4adea0 
  4add73:	jmp    4ade16 
  4add78:	mov    rbp,QWORD PTR [rsp+0x48]
  4add7d:	cmp    rbp,rbx
  4add80:	jae    4ae434 
  4add86:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4add8e:	mov    r9,QWORD PTR [rcx+0x8]
  4add92:	mov    r10,QWORD PTR [rsp+0x80]
  4add9a:	mov    rcx,QWORD PTR [r10+rbp*8]
  4add9e:	lea    r13,[rcx+0x1]
  4adda2:	mov    QWORD PTR [r10+rbp*8],r13
  4adda6:	cmp    rcx,0x18
  4addaa:	jae    4ae400 
  4addb0:	sub    r9d,DWORD PTR [rsp+0xa8]
  4addb8:	add    r9d,edi
  4addbb:	mov    r10,QWORD PTR [rsp+0x190]
  4addc3:	mov    DWORD PTR [r10+rcx*8],r8d
  4addc7:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4addcd:	cmp    r13,0x18
  4addd1:	jne    4ade03 
  4addd3:	mov    bpl,0x1
  4addd6:	mov    edx,0x1
  4adddb:	mov    QWORD PTR [rsp+0x50],0x0
  4adde4:	mov    QWORD PTR [rsp+0xa8],0x0
  4addf0:	mov    rcx,QWORD PTR [rsp+0x90]
  4addf8:	test   r12d,r12d
  4addfb:	jns    4adea0 
  4ade01:	jmp    4ade16 
  4ade03:	xor    ebp,ebp
  4ade05:	mov    rcx,QWORD PTR [rsp+0x90]
  4ade0d:	test   r12d,r12d
  4ade10:	jns    4adea0 
  4ade16:	cmp    rcx,rbx
  4ade19:	jae    4ae415 
  4ade1f:	mov    r14d,ebp
  4ade22:	mov    rbp,r15
  4ade25:	mov    r15,rdx
  4ade28:	mov    rdx,QWORD PTR [rsp+0x198]
  4ade30:	mov    r9,QWORD PTR [rdx+0x8]
  4ade34:	mov    r10,QWORD PTR [rsp+0x80]
  4ade3c:	mov    rdx,rcx
  4ade3f:	mov    rcx,QWORD PTR [r10+rcx*8]
  4ade43:	lea    r13,[rcx+0x1]
  4ade47:	mov    QWORD PTR [r10+rdx*8],r13
  4ade4b:	cmp    rcx,0x17
  4ade4f:	ja     4ae400 
  4ade55:	sub    r9d,DWORD PTR [rsp+0x60]
  4ade5a:	add    r9d,edi
  4ade5d:	mov    rdx,QWORD PTR [rsp+0x178]
  4ade65:	mov    DWORD PTR [rdx+rcx*8],r12d
  4ade69:	mov    WORD PTR [rdx+rcx*8+0x4],r9w
  4ade6f:	cmp    r13,0x18
  4ade73:	mov    rdx,r15
  4ade76:	mov    r15,rbp
  4ade79:	mov    ebp,r14d
  4ade7c:	mov    r14,QWORD PTR [rsp+0xb0]
  4ade84:	jne    4adea0 
  4ade86:	mov    bpl,0x1
  4ade89:	mov    ecx,0x1
  4ade8e:	mov    QWORD PTR [rsp+0x78],rcx
  4ade93:	mov    QWORD PTR [rsp+0x60],0x0
  4ade9c:	nop    DWORD PTR [rax+0x0]
  4adea0:	test   r11d,r11d
  4adea3:	jns    4adf10 
  4adea5:	cmp    r15,rbx
  4adea8:	jae    4ae42f 
  4adeae:	mov    rcx,QWORD PTR [rsp+0x180]
  4adeb6:	mov    r9,QWORD PTR [rcx+0x8]
  4adeba:	mov    r10,QWORD PTR [rsp+0x80]
  4adec2:	mov    rcx,QWORD PTR [r10+r15*8]
  4adec6:	lea    r13,[rcx+0x1]
  4adeca:	mov    QWORD PTR [r10+r15*8],r13
  4adece:	cmp    rcx,0x17
  4aded2:	ja     4ae400 
  4aded8:	sub    r9d,DWORD PTR [rsp+0x58]
  4adedd:	add    r9d,edi
  4adee0:	mov    r10,QWORD PTR [rsp+0x168]
  4adee8:	mov    DWORD PTR [r10+rcx*8],r11d
  4adeec:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4adef2:	cmp    r13,0x18
  4adef6:	jne    4adf10 
  4adef8:	mov    bpl,0x1
  4adefb:	mov    ecx,0x1
  4adf00:	mov    QWORD PTR [rsp+0x70],rcx
  4adf05:	mov    QWORD PTR [rsp+0x58],0x0
  4adf0e:	xchg   ax,ax
  4adf10:	test   eax,eax
  4adf12:	jns    4adcb0 
  4adf18:	mov    rcx,QWORD PTR [rsp+0x188]
  4adf20:	cmp    rcx,rbx
  4adf23:	jae    4ae415 
  4adf29:	mov    r14d,ebp
  4adf2c:	mov    r9,QWORD PTR [rsp+0x170]
  4adf34:	mov    r9,QWORD PTR [r9+0x8]
  4adf38:	mov    r10,QWORD PTR [rsp+0x80]
  4adf40:	mov    rbp,rcx
  4adf43:	mov    rcx,QWORD PTR [r10+rcx*8]
  4adf47:	lea    r13,[rcx+0x1]
  4adf4b:	mov    QWORD PTR [r10+rbp*8],r13
  4adf4f:	cmp    rcx,0x17
  4adf53:	ja     4ae400 
  4adf59:	mov    r10,QWORD PTR [rsp+0x158]
  4adf61:	add    r10d,edi
  4adf64:	add    r9d,r10d
  4adf67:	mov    r10,QWORD PTR [rsp+0x160]
  4adf6f:	mov    DWORD PTR [r10+rcx*8],eax
  4adf73:	mov    WORD PTR [r10+rcx*8+0x4],r9w
  4adf79:	cmp    r13,0x18
  4adf7d:	mov    ebp,r14d
  4adf80:	mov    r14,QWORD PTR [rsp+0xb0]
  4adf88:	jne    4adcb0 
  4adf8e:	mov    QWORD PTR [rsp+0x8],rdx
  4adf93:	mov    rcx,QWORD PTR [rsp+0x50]
  4adf98:	mov    QWORD PTR [rsp+0x10],rcx
  4adf9d:	mov    r15,QWORD PTR [rsp+0x60]
  4adfa2:	mov    QWORD PTR [rsp+0x20],r15
  4adfa7:	mov    rsi,QWORD PTR [rsp+0x78]
  4adfac:	mov    QWORD PTR [rsp+0x18],rsi
  4adfb1:	mov    r10,QWORD PTR [rsp+0x58]
  4adfb6:	mov    QWORD PTR [rsp+0x30],r10
  4adfbb:	mov    r9,rdx
  4adfbe:	mov    rdx,QWORD PTR [rsp+0x70]
  4adfc3:	mov    QWORD PTR [rsp+0x28],rdx
  4adfc8:	mov    QWORD PTR [rsp+0x38],0x1
  4adfd1:	mov    QWORD PTR [rsp+0x40],0x0
  4adfda:	mov    ecx,0x1
  4adfdf:	mov    QWORD PTR [rsp+0x98],rcx
  4adfe7:	jmp    4ae0af 
  4adfec:	nop    DWORD PTR [rax+0x0]
  4adff0:	mov    QWORD PTR [rsp+0x8],rdx
  4adff5:	mov    rcx,QWORD PTR [rsp+0x50]
  4adffa:	mov    QWORD PTR [rsp+0x10],rcx
  4adfff:	mov    r15,QWORD PTR [rsp+0x60]
  4ae004:	mov    QWORD PTR [rsp+0x20],r15
  4ae009:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae00e:	mov    QWORD PTR [rsp+0x18],rsi
  4ae013:	mov    r10,QWORD PTR [rsp+0x58]
  4ae018:	mov    QWORD PTR [rsp+0x30],r10
  4ae01d:	mov    r9,rdx
  4ae020:	mov    rdx,QWORD PTR [rsp+0x70]
  4ae025:	mov    QWORD PTR [rsp+0x28],rdx
  4ae02a:	mov    rdi,QWORD PTR [rsp+0x140]
  4ae032:	jmp    4ae0af 
  4ae034:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae040:	xor    edi,edi
  4ae042:	test   rdx,rdx
  4ae045:	jne    4ae104 
  4ae04b:	nop    DWORD PTR [rax+rax*1+0x0]
  4ae050:	test   r15,r15
  4ae053:	jne    4ae126 
  4ae059:	test   r10,r10
  4ae05c:	jne    4ae14b 
  4ae062:	mov    rdx,QWORD PTR [rsp+0x40]
  4ae067:	test   rdx,rdx
  4ae06a:	jne    4ae175 
  4ae070:	jmp    4ad79c 
  4ae075:	mov    QWORD PTR [rsp+0x8],rdx
  4ae07a:	mov    rcx,QWORD PTR [rsp+0x50]
  4ae07f:	mov    QWORD PTR [rsp+0x10],rcx
  4ae084:	mov    r15,QWORD PTR [rsp+0x60]
  4ae089:	mov    QWORD PTR [rsp+0x20],r15
  4ae08e:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae093:	mov    QWORD PTR [rsp+0x18],rsi
  4ae098:	mov    r10,QWORD PTR [rsp+0x58]
  4ae09d:	mov    QWORD PTR [rsp+0x30],r10
  4ae0a2:	mov    r9,rdx
  4ae0a5:	mov    rdx,QWORD PTR [rsp+0x70]
  4ae0aa:	mov    QWORD PTR [rsp+0x28],rdx
  4ae0af:	mov    DWORD PTR [rsp+0xc8],r8d
  4ae0b7:	mov    DWORD PTR [rsp+0xd8],r12d
  4ae0bf:	mov    DWORD PTR [rsp+0xe8],r11d
  4ae0c7:	mov    DWORD PTR [rsp+0xf8],eax
  4ae0ce:	mov    rcx,rdx
  4ae0d1:	mov    r8,rsi
  4ae0d4:	mov    r12,r9
  4ae0d7:	mov    esi,DWORD PTR [rsp+0xa4]
  4ae0de:	mov    r11,QWORD PTR [rsp+0x88]
  4ae0e6:	mov    rbp,QWORD PTR [rsp+0x150]
  4ae0ee:	mov    r9,QWORD PTR [rsp+0x148]
  4ae0f6:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae0fb:	test   rdx,rdx
  4ae0fe:	je     4ae050 
  4ae104:	mov    rax,rdx
  4ae107:	sub    rax,rdi
  4ae10a:	jb     4ae3cb 
  4ae110:	add    r12,rdi
  4ae113:	mov    QWORD PTR [rsp+0x8],r12
  4ae118:	mov    QWORD PTR [rsp+0x10],rax
  4ae11d:	test   r15,r15
  4ae120:	je     4ae059 
  4ae126:	mov    rax,r15
  4ae129:	mov    rdx,r15
  4ae12c:	sub    rax,rdi
  4ae12f:	jb     4ae3cb 
  4ae135:	add    r8,rdi
  4ae138:	mov    QWORD PTR [rsp+0x18],r8
  4ae13d:	mov    QWORD PTR [rsp+0x20],rax
  4ae142:	test   r10,r10
  4ae145:	je     4ae062 
  4ae14b:	mov    rax,r10
  4ae14e:	mov    rdx,r10
  4ae151:	sub    rax,rdi
  4ae154:	jb     4ae3cb 
  4ae15a:	add    rcx,rdi
  4ae15d:	mov    QWORD PTR [rsp+0x28],rcx
  4ae162:	mov    QWORD PTR [rsp+0x30],rax
  4ae167:	mov    rdx,QWORD PTR [rsp+0x40]
  4ae16c:	test   rdx,rdx
  4ae16f:	je     4ad79c 
  4ae175:	mov    rax,rdx
  4ae178:	sub    rax,rdi
  4ae17b:	jb     4ae3cb 
  4ae181:	mov    rcx,QWORD PTR [rsp+0x98]
  4ae189:	add    rcx,rdi
  4ae18c:	mov    QWORD PTR [rsp+0x38],rcx
  4ae191:	mov    QWORD PTR [rsp+0x40],rax
  4ae196:	jmp    4ad79c 
  4ae19b:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ae1a3:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ae1ab:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ae1b3:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ae1bb:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ae1c3:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ae1cb:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ae1d3:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ae1db:	mov    QWORD PTR [rsp+0x240],0x0
  4ae1e7:	xor    r12d,r12d
  4ae1ea:	jmp    4ae27d 
  4ae1ef:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ae1f7:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ae1ff:	cmp    rdi,rbx
  4ae202:	jae    4ae449 
  4ae208:	shl    rdi,0x4
  4ae20c:	mov    rsi,QWORD PTR [r14+rdi*1]
  4ae210:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4ae215:	mov    rcx,rdx
  4ae218:	sub    rcx,r8
  4ae21b:	lea    rax,[rsp+0x128]
  4ae223:	mov    QWORD PTR [rsp+0x1d0],rax
  4ae22b:	lea    rax,[rsp+0xb8]
  4ae233:	mov    QWORD PTR [rsp+0x1d8],rax
  4ae23b:	lea    rax,[rsp+0x1c8]
  4ae243:	mov    QWORD PTR [rsp+0x1e0],rax
  4ae24b:	mov    rdi,QWORD PTR [rsp+0x68]
  4ae250:	mov    QWORD PTR [rsp+0x1e8],rdi
  4ae258:	lea    r8,[rsp+0x1d0]
  4ae260:	lea    r9,[rip+0x1e8731]        # 696998 
  4ae267:	call   60f1f0 
  4ae26c:	nop    DWORD PTR [rax+0x0]
  4ae270:	inc    r12
  4ae273:	cmp    r12,0x4
  4ae277:	je     4ae3b9 
  4ae27d:	mov    rax,r12
  4ae280:	shl    rax,0x4
  4ae284:	lea    rdx,[rsp+0x200]
  4ae28c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ae290:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ae294:	mov    QWORD PTR [rsp+0xb8],r12
  4ae29c:	mov    r8,QWORD PTR [rsp+rax*1+0x10]
  4ae2a1:	cmp    r8,0x40
  4ae2a5:	jb     4ae2e0 
  4ae2a7:	mov    rdi,QWORD PTR [rsp+0x68]
  4ae2ac:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4ae2b3:	add    rsi,QWORD PTR [rdi+0x270]
  4ae2ba:	mov    rdi,r8
  4ae2bd:	shr    rdi,0x2
  4ae2c1:	cmp    rsi,rdi
  4ae2c4:	ja     4ae2e5 
  4ae2c6:	mov    rsi,QWORD PTR [rsp+0x68]
  4ae2cb:	cmp    QWORD PTR [rsi+0x298],0x0
  4ae2d3:	jne    4ae2e5 
  4ae2d5:	jmp    4ae1ef 
  4ae2da:	nop    WORD PTR [rax+rax*1+0x0]
  4ae2e0:	test   r8,r8
  4ae2e3:	je     4ae270 
  4ae2e5:	add    rax,rsp
  4ae2e8:	add    rax,0x8
  4ae2ec:	mov    rsi,QWORD PTR [rax]
  4ae2ef:	mov    r9d,0x1
  4ae2f5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae300:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ae306:	movzx  eax,WORD PTR [rcx+rax*2]
  4ae30a:	mov    rdi,QWORD PTR [rcx+0x210]
  4ae311:	mov    r10d,DWORD PTR [rcx+0x218]
  4ae318:	sub    rdi,r10
  4ae31b:	shl    rdi,0x2
  4ae31f:	add    rdi,QWORD PTR [rcx+0x208]
  4ae326:	movsxd rdx,edx
  4ae329:	add    rdi,rax
  4ae32c:	mov    edx,DWORD PTR [rdi+rdx*4]
  4ae32f:	test   edx,edx
  4ae331:	jns    4ae3a8 
  4ae333:	mov    rax,QWORD PTR [rsp+0xb8]
  4ae33b:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ae343:	cmp    rdi,rbx
  4ae346:	jae    4ae3f0 
  4ae34c:	mov    r10,rdi
  4ae34f:	shl    r10,0x4
  4ae353:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4ae358:	shl    rax,0x4
  4ae35c:	mov    rbp,QWORD PTR [rsp+rax*1+0x10]
  4ae361:	mov    r15,QWORD PTR [rsp+0x128]
  4ae369:	mov    r11,QWORD PTR [rsp+0x130]
  4ae371:	mov    rax,QWORD PTR [r15+rdi*8]
  4ae375:	lea    r13,[rax+0x1]
  4ae379:	mov    QWORD PTR [r15+rdi*8],r13
  4ae37d:	cmp    rax,0x18
  4ae381:	jae    4ae3db 
  4ae383:	sub    r10d,ebp
  4ae386:	add    r10d,r9d
  4ae389:	lea    rdi,[rdi+rdi*2]
  4ae38d:	shl    rdi,0x6
  4ae391:	add    r11,rdi
  4ae394:	mov    DWORD PTR [r11+rax*8],edx
  4ae398:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ae39e:	cmp    r13,0x18
  4ae3a2:	je     4ae270 
  4ae3a8:	cmp    r8,r9
  4ae3ab:	je     4ae270 
  4ae3b1:	inc    r9
  4ae3b4:	jmp    4ae300 
  4ae3b9:	add    rsp,0x248
  4ae3c0:	pop    rbx
  4ae3c1:	pop    r12
  4ae3c3:	pop    r13
  4ae3c5:	pop    r14
  4ae3c7:	pop    r15
  4ae3c9:	pop    rbp
  4ae3ca:	ret
  4ae3cb:	lea    rcx,[rip+0x1e851e]        # 6968f0 
  4ae3d2:	mov    rsi,rdx
  4ae3d5:	call   QWORD PTR [rip+0x1f1865]        # 69fc40 
  4ae3db:	lea    rdx,[rip+0x1ea89e]        # 698c80 
  4ae3e2:	mov    esi,0x18
  4ae3e7:	mov    rdi,rax
  4ae3ea:	call   QWORD PTR [rip+0x1f1818]        # 69fc08 
  4ae3f0:	lea    rdx,[rip+0x1ea811]        # 698c08 
  4ae3f7:	mov    rsi,rbx
  4ae3fa:	call   QWORD PTR [rip+0x1f1808]        # 69fc08 
  4ae400:	lea    rdx,[rip+0x1ea879]        # 698c80 
  4ae407:	mov    esi,0x18
  4ae40c:	mov    rdi,rcx
  4ae40f:	call   QWORD PTR [rip+0x1f17f3]        # 69fc08 
  4ae415:	mov    QWORD PTR [rsp+0x48],rcx
  4ae41a:	lea    rdx,[rip+0x1ea7e7]        # 698c08 
  4ae421:	mov    rdi,QWORD PTR [rsp+0x48]
  4ae426:	mov    rsi,rbx
  4ae429:	call   QWORD PTR [rip+0x1f17d9]        # 69fc08 
  4ae42f:	mov    QWORD PTR [rsp+0x48],r15
  4ae434:	lea    rdx,[rip+0x1ea7cd]        # 698c08 
  4ae43b:	mov    rdi,QWORD PTR [rsp+0x48]
  4ae440:	mov    rsi,rbx
  4ae443:	call   QWORD PTR [rip+0x1f17bf]        # 69fc08 
  4ae449:	lea    rdx,[rip+0x1e84b8]        # 696908 
  4ae450:	mov    rsi,rbx
  4ae453:	call   QWORD PTR [rip+0x1f17af]        # 69fc08 
  4ae459:	lea    r8,[rip+0x1ed970]        # 69bdd0 
  4ae460:	mov    rsi,rcx
  4ae463:	mov    rdx,rax
  4ae466:	call   QWORD PTR [rip+0x1f1934]        # 69fda0 
  4ae46c:	lea    r8,[rip+0x1ed975]        # 69bde8 
  4ae473:	mov    rsi,rcx
  4ae476:	call   QWORD PTR [rip+0x1f1924]        # 69fda0 
