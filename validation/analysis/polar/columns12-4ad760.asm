
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ad760 :
  4ad760:	push   rbp
  4ad761:	push   r15
  4ad763:	push   r14
  4ad765:	push   r13
  4ad767:	push   r12
  4ad769:	push   rbx
  4ad76a:	sub    rsp,0x248
  4ad771:	mov    rbx,rcx
  4ad774:	mov    rbp,rdx
  4ad777:	mov    r15,rdi
  4ad77a:	mov    QWORD PTR [rsp+0xa8],r8
  4ad782:	mov    QWORD PTR [rsp+0x120],r8
  4ad78a:	mov    QWORD PTR [rsp+0x138],r9
  4ad792:	mov    QWORD PTR [rsp+0x128],r9
  4ad79a:	mov    QWORD PTR [rsp+0xc0],rdi
  4ad7a2:	mov    DWORD PTR [rsp+0xc8],0x0
  4ad7ad:	mov    QWORD PTR [rsp+0xd0],rdi
  4ad7b5:	mov    DWORD PTR [rsp+0xd8],0x0
  4ad7c0:	mov    QWORD PTR [rsp+0xe0],rdi
  4ad7c8:	mov    DWORD PTR [rsp+0xe8],0x0
  4ad7d3:	mov    QWORD PTR [rsp+0xf0],rdi
  4ad7db:	mov    DWORD PTR [rsp+0xf8],0x0
  4ad7e6:	pxor   xmm0,xmm0
  4ad7ea:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ad7f3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4ad7fc:	mov    QWORD PTR [rsp+0x18],0x1
  4ad805:	mov    QWORD PTR [rsp+0x20],0x0
  4ad80e:	mov    QWORD PTR [rsp+0x28],0x1
  4ad817:	mov    QWORD PTR [rsp+0x30],0x0
  4ad820:	mov    QWORD PTR [rsp+0x38],0x1
  4ad829:	mov    QWORD PTR [rsp+0x40],0x0
  4ad832:	mov    QWORD PTR [rsp+0x48],0x1
  4ad83b:	mov    QWORD PTR [rsp+0x50],0x0
  4ad844:	mov    r13,rcx
  4ad847:	shl    r13,0x4
  4ad84b:	add    r13,rdx
  4ad84e:	xor    r11d,r11d
  4ad851:	mov    QWORD PTR [rsp+0xa0],rdx
  4ad859:	mov    DWORD PTR [rsp+0x74],esi
  4ad85d:	mov    QWORD PTR [rsp+0x130],r13
  4ad865:	test   sil,0x1
  4ad869:	je     4adaa0 
  4ad86f:	mov    eax,0x4
  4ad874:	xor    r12d,r12d
  4ad877:	movabs rsi,0x8080808080808080
  4ad881:	lea    r8,[r12*8+0x4]
  4ad889:	inc    r12
  4ad88c:	neg    rax
  4ad88f:	nop
  4ad890:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ad896:	je     4ad8c3 
  4ad898:	add    r8,0x8
  4ad89c:	lea    rcx,[rax+r12*1]
  4ad8a0:	inc    rcx
  4ad8a3:	inc    r12
  4ad8a6:	cmp    rcx,0x1
  4ad8aa:	jne    4ad890 
  4ad8ac:	jmp    4adb80 
  4ad8b1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad8c0:	inc    r11
  4ad8c3:	cmp    rbp,r13
  4ad8c6:	je     4ae27e 
  4ad8cc:	mov    rax,rbp
  4ad8cf:	add    rbp,0x10
  4ad8d3:	mov    rcx,QWORD PTR [rax+0x8]
  4ad8d7:	lea    rdx,[rcx-0x1]
  4ad8db:	cmp    rdx,0xffe
  4ad8e2:	ja     4ad8c0 
  4ad8e4:	mov    rdi,QWORD PTR [rax]
  4ad8e7:	cmp    BYTE PTR [rdi],0x0
  4ad8ea:	js     4ada8e 
  4ad8f0:	mov    r14,r11
  4ad8f3:	mov    edx,ecx
  4ad8f5:	and    edx,0xfc0
  4ad8fb:	lea    r9,[rdi+rdx*1]
  4ad8ff:	test   rdx,rdx
  4ad902:	je     4ad952 
  4ad904:	xor    eax,eax
  4ad906:	cs nop WORD PTR [rax+rax*1+0x0]
  4ad910:	lea    r10,[rdi+rax*1]
  4ad914:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ad919:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ad91f:	por    xmm1,xmm0
  4ad923:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ad929:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ad92f:	por    xmm2,xmm0
  4ad933:	por    xmm2,xmm1
  4ad937:	pmovmskb r11d,xmm2
  4ad93c:	test   r11d,r11d
  4ad93f:	jne    4ada30 
  4ad945:	add    rax,0x40
  4ad949:	add    r10,0x40
  4ad94d:	cmp    r10,r9
  4ad950:	jne    4ad910 
  4ad952:	mov    rax,rcx
  4ad955:	and    rax,0x38
  4ad959:	mov    r11,r14
  4ad95c:	je     4ad983 
  4ad95e:	xor    r10d,r10d
  4ad961:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad970:	test   QWORD PTR [r9+r10*1],rsi
  4ad974:	jne    4ada07 
  4ad97a:	add    r10,0x8
  4ad97e:	cmp    rax,r10
  4ad981:	jne    4ad970 
  4ad983:	mov    r10d,ecx
  4ad986:	and    r10d,0x7
  4ad98a:	je     4ad8c0 
  4ad990:	cmp    BYTE PTR [r9+rax*1],0x0
  4ad995:	js     4ada07 
  4ad997:	cmp    r10d,0x1
  4ad99b:	je     4ad8c0 
  4ad9a1:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ad9a7:	js     4ada07 
  4ad9a9:	cmp    r10d,0x2
  4ad9ad:	je     4ad8c0 
  4ad9b3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ad9b9:	js     4ada07 
  4ad9bb:	cmp    r10d,0x3
  4ad9bf:	je     4ad8c0 
  4ad9c5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ad9cb:	js     4ada07 
  4ad9cd:	cmp    r10d,0x4
  4ad9d1:	je     4ad8c0 
  4ad9d7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ad9dd:	js     4ada07 
  4ad9df:	cmp    r10d,0x5
  4ad9e3:	je     4ad8c0 
  4ad9e9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ad9ef:	js     4ada07 
  4ad9f1:	cmp    r10d,0x6
  4ad9f5:	je     4ad8c0 
  4ad9fb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ada01:	jns    4ad8c0 
  4ada07:	test   rdx,rdx
  4ada0a:	je     4ada1b 
  4ada0c:	cmp    rdx,rcx
  4ada0f:	je     4ada1b 
  4ada11:	cmp    BYTE PTR [r9],0xc0
  4ada15:	jl     4ae526 
  4ada1b:	and    ecx,0x3f
  4ada1e:	mov    r10,r9
  4ada21:	jmp    4ada51 
  4ada23:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ada30:	test   rax,rax
  4ada33:	mov    r11,r14
  4ada36:	je     4ada4e 
  4ada38:	cmp    rcx,rax
  4ada3b:	jbe    4ada48 
  4ada3d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ada41:	jge    4ada4e 
  4ada43:	jmp    4ae513 
  4ada48:	jne    4ae513 
  4ada4e:	sub    rcx,rax
  4ada51:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ada5d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4ada65:	inc    r11
  4ada68:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4ada6d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4ada72:	cmp    r12,0x5
  4ada76:	mov    eax,0x4
  4ada7b:	cmovae rax,r12
  4ada7f:	cmp    r12,0x3
  4ada83:	jbe    4ad881 
  4ada89:	jmp    4adb80 
  4ada8e:	mov    r10,rdi
  4ada91:	jmp    4ada51 
  4ada93:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adaa0:	mov    edx,0x4
  4adaa5:	xor    eax,eax
  4adaa7:	lea    rcx,[rax*8+0x4]
  4adaaf:	inc    rax
  4adab2:	neg    rdx
  4adab5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adac0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4adac6:	je     4adaf0 
  4adac8:	add    rcx,0x8
  4adacc:	lea    rdi,[rdx+rax*1]
  4adad0:	inc    rdi
  4adad3:	inc    rax
  4adad6:	cmp    rdi,0x1
  4adada:	jne    4adac0 
  4adadc:	jmp    4adb80 
  4adae1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adaf0:	cmp    rbp,r13
  4adaf3:	je     4ae27e 
  4adaf9:	mov    r9,r11
  4adafc:	mov    rdi,rbp
  4adaff:	nop
  4adb00:	mov    rdx,QWORD PTR [rdi+0x8]
  4adb04:	lea    r8,[rdx-0x1]
  4adb08:	cmp    r8,0xffe
  4adb0f:	jbe    4adb30 
  4adb11:	add    rdi,0x10
  4adb15:	inc    r9
  4adb18:	cmp    rdi,r13
  4adb1b:	jne    4adb00 
  4adb1d:	jmp    4ae27e 
  4adb22:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adb30:	mov    r8,QWORD PTR [rdi]
  4adb33:	lea    r11,[r9+0x1]
  4adb37:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4adb42:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4adb4a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4adb4f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4adb54:	cmp    rax,0x5
  4adb58:	mov    edx,0x4
  4adb5d:	cmovae rdx,rax
  4adb61:	lea    rbp,[rdi+0x10]
  4adb65:	cmp    rax,0x3
  4adb69:	jbe    4adaa7 
  4adb6f:	inc    r9
  4adb72:	add    rdi,0x10
  4adb76:	mov    r11,r9
  4adb79:	mov    rbp,rdi
  4adb7c:	nop    DWORD PTR [rax+0x0]
  4adb80:	mov    r14,QWORD PTR [rsp+0x18]
  4adb85:	mov    rdx,QWORD PTR [rsp+0x20]
  4adb8a:	mov    r12,QWORD PTR [rsp+0x28]
  4adb8f:	mov    r8,QWORD PTR [rsp+0x30]
  4adb94:	mov    r9,QWORD PTR [rsp+0x38]
  4adb99:	mov    rdi,QWORD PTR [rsp+0x40]
  4adb9e:	mov    rax,QWORD PTR [rsp+0x48]
  4adba3:	mov    QWORD PTR [rsp+0x98],rax
  4adbab:	cmp    rdx,r8
  4adbae:	mov    rsi,r8
  4adbb1:	cmovb  rsi,rdx
  4adbb5:	mov    rcx,QWORD PTR [rsp+0x50]
  4adbba:	cmp    rsi,rdi
  4adbbd:	mov    QWORD PTR [rsp+0x10],rdi
  4adbc2:	cmovae rsi,rdi
  4adbc6:	cmp    rsi,rcx
  4adbc9:	cmovae rsi,rcx
  4adbcd:	test   rsi,rsi
  4adbd0:	mov    QWORD PTR [rsp+0x60],r9
  4adbd5:	je     4ae0b0 
  4adbdb:	mov    QWORD PTR [rsp+0x8],r8
  4adbe0:	mov    QWORD PTR [rsp+0x148],rbp
  4adbe8:	mov    QWORD PTR [rsp+0x150],r11
  4adbf0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4adbf8:	mov    rdi,QWORD PTR [rsp+0x100]
  4adc00:	mov    r8,QWORD PTR [rsp+0x108]
  4adc08:	mov    r11,rdi
  4adc0b:	shl    r11,0x4
  4adc0f:	mov    rax,QWORD PTR [rsp+0xa0]
  4adc17:	add    r11,rax
  4adc1a:	mov    QWORD PTR [rsp+0x1a8],r11
  4adc22:	mov    r11,r8
  4adc25:	shl    r11,0x4
  4adc29:	add    r11,rax
  4adc2c:	mov    QWORD PTR [rsp+0x1a0],r11
  4adc34:	mov    r11,QWORD PTR [rsp+0x110]
  4adc3c:	mov    r13,r11
  4adc3f:	shl    r13,0x4
  4adc43:	add    r13,rax
  4adc46:	mov    QWORD PTR [rsp+0x188],r13
  4adc4e:	mov    r13,QWORD PTR [rsp+0x118]
  4adc56:	mov    rbp,r13
  4adc59:	shl    rbp,0x4
  4adc5d:	add    rbp,rax
  4adc60:	mov    QWORD PTR [rsp+0x170],rbp
  4adc68:	mov    QWORD PTR [rsp+0x58],rdi
  4adc6d:	lea    rdi,[rdi+rdi*2]
  4adc71:	shl    rdi,0x6
  4adc75:	mov    rax,QWORD PTR [rsp+0x138]
  4adc7d:	add    rdi,rax
  4adc80:	mov    QWORD PTR [rsp+0x190],rdi
  4adc88:	mov    QWORD PTR [rsp+0x1b0],r8
  4adc90:	lea    rdi,[r8+r8*2]
  4adc94:	shl    rdi,0x6
  4adc98:	add    rdi,rax
  4adc9b:	mov    QWORD PTR [rsp+0x178],rdi
  4adca3:	mov    QWORD PTR [rsp+0x198],r11
  4adcab:	lea    rdi,[r11+r11*2]
  4adcaf:	shl    rdi,0x6
  4adcb3:	add    rdi,rax
  4adcb6:	mov    QWORD PTR [rsp+0x168],rdi
  4adcbe:	mov    QWORD PTR [rsp+0x180],r13
  4adcc6:	lea    rdi,[r13*2+0x0]
  4adcce:	add    rdi,r13
  4adcd1:	shl    rdi,0x6
  4adcd5:	add    rdi,rax
  4adcd8:	mov    QWORD PTR [rsp+0x160],rdi
  4adce0:	mov    QWORD PTR [rsp+0x140],rsi
  4adce8:	neg    rsi
  4adceb:	mov    QWORD PTR [rsp+0x1b8],rsi
  4adcf3:	neg    ecx
  4adcf5:	movzx  eax,cx
  4adcf8:	mov    QWORD PTR [rsp+0x158],rax
  4add00:	mov    r11d,DWORD PTR [rsp+0xd8]
  4add08:	mov    ebp,DWORD PTR [rsp+0xe8]
  4add0f:	mov    r8d,DWORD PTR [rsp+0xf8]
  4add17:	mov    rsi,QWORD PTR [r15+0x208]
  4add1e:	mov    rcx,rdx
  4add21:	mov    edx,DWORD PTR [r15+0x218]
  4add28:	mov    edi,0x1
  4add2d:	mov    QWORD PTR [rsp+0x78],r9
  4add32:	mov    QWORD PTR [rsp+0x80],r12
  4add3a:	mov    QWORD PTR [rsp+0x1c0],r14
  4add42:	mov    QWORD PTR [rsp+0x88],r14
  4add4a:	mov    QWORD PTR [rsp+0x90],rcx
  4add52:	mov    QWORD PTR [rsp+0xb0],rcx
  4add5a:	mov    rax,QWORD PTR [rsp+0xa8]
  4add62:	mov    r13,r9
  4add65:	mov    QWORD PTR [rsp+0x68],r12
  4add6a:	jmp    4add94 
  4add6c:	nop    DWORD PTR [rax+0x0]
  4add70:	test   r9b,r9b
  4add73:	jne    4ae14f 
  4add79:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4add81:	add    rcx,rdi
  4add84:	inc    rcx
  4add87:	inc    rdi
  4add8a:	cmp    rcx,0x1
  4add8e:	je     4ae100 
  4add94:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4add9c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4adda1:	movzx  ecx,WORD PTR [r15+rcx*2]
  4adda6:	mov    r9d,r10d
  4adda9:	add    rcx,rsi
  4addac:	mov    r10d,DWORD PTR [rcx+r9*4]
  4addb0:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4addb6:	movzx  ecx,WORD PTR [r15+rcx*2]
  4addbb:	mov    r9d,r11d
  4addbe:	add    rcx,rsi
  4addc1:	mov    r11d,DWORD PTR [rcx+r9*4]
  4addc5:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4addcb:	movzx  ecx,WORD PTR [r15+rcx*2]
  4addd0:	mov    r9d,ebp
  4addd3:	add    rcx,rsi
  4addd6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4addda:	mov    rcx,QWORD PTR [rsp+0x98]
  4adde2:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4adde7:	movzx  ecx,WORD PTR [r15+rcx*2]
  4addec:	mov    r8d,r8d
  4addef:	add    rcx,rsi
  4addf2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4addf6:	cmp    r8d,edx
  4addf9:	jae    4ade10 
  4addfb:	cmp    ebp,edx
  4addfd:	jae    4ade10 
  4addff:	cmp    r10d,edx
  4ade02:	jae    4ade10 
  4ade04:	cmp    r11d,edx
  4ade07:	jb     4add79 
  4ade0d:	nop    DWORD PTR [rax]
  4ade10:	cmp    r10d,edx
  4ade13:	jae    4ade30 
  4ade15:	xor    r9d,r9d
  4ade18:	cmp    r11d,DWORD PTR [r15+0x218]
  4ade1f:	jae    4adecf 
  4ade25:	jmp    4adf45 
  4ade2a:	nop    WORD PTR [rax+rax*1+0x0]
  4ade30:	mov    r14,QWORD PTR [rsp+0x58]
  4ade35:	cmp    r14,rbx
  4ade38:	jae    4ae4ee 
  4ade3e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4ade46:	mov    r9,QWORD PTR [rcx+0x8]
  4ade4a:	mov    rcx,QWORD PTR [rax+r14*8]
  4ade4e:	lea    r12,[rcx+0x1]
  4ade52:	mov    QWORD PTR [rax+r14*8],r12
  4ade56:	cmp    rcx,0x18
  4ade5a:	jae    4ae4d4 
  4ade60:	sub    r9d,DWORD PTR [rsp+0xb0]
  4ade68:	add    r9d,edi
  4ade6b:	mov    r14,QWORD PTR [rsp+0x190]
  4ade73:	mov    DWORD PTR [r14+rcx*8],r10d
  4ade77:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4ade7d:	cmp    r12,0x18
  4ade81:	jne    4adebe 
  4ade83:	mov    r9b,0x1
  4ade86:	mov    ecx,0x1
  4ade8b:	mov    QWORD PTR [rsp+0x88],rcx
  4ade93:	mov    QWORD PTR [rsp+0x90],0x0
  4ade9f:	mov    QWORD PTR [rsp+0xb0],0x0
  4adeab:	mov    r12,QWORD PTR [rsp+0x68]
  4adeb0:	cmp    r11d,DWORD PTR [r15+0x218]
  4adeb7:	jae    4adecf 
  4adeb9:	jmp    4adf45 
  4adebe:	xor    r9d,r9d
  4adec1:	mov    r12,QWORD PTR [rsp+0x68]
  4adec6:	cmp    r11d,DWORD PTR [r15+0x218]
  4adecd:	jb     4adf45 
  4adecf:	mov    r14,QWORD PTR [rsp+0x1b0]
  4aded7:	cmp    r14,rbx
  4adeda:	jae    4ae4e9 
  4adee0:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4adee8:	mov    r13,QWORD PTR [rcx+0x8]
  4adeec:	mov    rcx,QWORD PTR [rax+r14*8]
  4adef0:	lea    r12,[rcx+0x1]
  4adef4:	mov    QWORD PTR [rax+r14*8],r12
  4adef8:	cmp    rcx,0x17
  4adefc:	ja     4ae4d4 
  4adf02:	sub    r13d,DWORD PTR [rsp+0x8]
  4adf07:	add    r13d,edi
  4adf0a:	mov    r14,QWORD PTR [rsp+0x178]
  4adf12:	mov    DWORD PTR [r14+rcx*8],r11d
  4adf16:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4adf1c:	cmp    r12,0x18
  4adf20:	mov    r13,QWORD PTR [rsp+0x60]
  4adf25:	mov    r12,QWORD PTR [rsp+0x68]
  4adf2a:	jne    4adf45 
  4adf2c:	mov    r9b,0x1
  4adf2f:	mov    ecx,0x1
  4adf34:	mov    QWORD PTR [rsp+0x80],rcx
  4adf3c:	mov    QWORD PTR [rsp+0x8],0x0
  4adf45:	cmp    ebp,DWORD PTR [r15+0x218]
  4adf4c:	jb     4adfc1 
  4adf4e:	mov    r14,QWORD PTR [rsp+0x198]
  4adf56:	cmp    r14,rbx
  4adf59:	jae    4ae4e9 
  4adf5f:	mov    rcx,QWORD PTR [rsp+0x188]
  4adf67:	mov    r13,QWORD PTR [rcx+0x8]
  4adf6b:	mov    rcx,QWORD PTR [rax+r14*8]
  4adf6f:	lea    r12,[rcx+0x1]
  4adf73:	mov    QWORD PTR [rax+r14*8],r12
  4adf77:	cmp    rcx,0x17
  4adf7b:	ja     4ae4d4 
  4adf81:	sub    r13d,DWORD PTR [rsp+0x10]
  4adf86:	add    r13d,edi
  4adf89:	mov    r14,QWORD PTR [rsp+0x168]
  4adf91:	mov    DWORD PTR [r14+rcx*8],ebp
  4adf95:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4adf9b:	cmp    r12,0x18
  4adf9f:	mov    r13,QWORD PTR [rsp+0x60]
  4adfa4:	mov    r12,QWORD PTR [rsp+0x68]
  4adfa9:	jne    4adfc1 
  4adfab:	mov    r9b,0x1
  4adfae:	mov    ecx,0x1
  4adfb3:	mov    QWORD PTR [rsp+0x78],rcx
  4adfb8:	mov    QWORD PTR [rsp+0x10],0x0
  4adfc1:	cmp    r8d,DWORD PTR [r15+0x218]
  4adfc8:	jb     4add70 
  4adfce:	mov    r14,QWORD PTR [rsp+0x180]
  4adfd6:	cmp    r14,rbx
  4adfd9:	jae    4ae4e9 
  4adfdf:	mov    rcx,QWORD PTR [rsp+0x170]
  4adfe7:	mov    r13,QWORD PTR [rcx+0x8]
  4adfeb:	mov    rcx,QWORD PTR [rax+r14*8]
  4adfef:	lea    r12,[rcx+0x1]
  4adff3:	mov    QWORD PTR [rax+r14*8],r12
  4adff7:	cmp    rcx,0x17
  4adffb:	ja     4ae4d4 
  4ae001:	mov    rax,QWORD PTR [rsp+0x158]
  4ae009:	add    eax,edi
  4ae00b:	add    r13d,eax
  4ae00e:	mov    rax,QWORD PTR [rsp+0x160]
  4ae016:	mov    DWORD PTR [rax+rcx*8],r8d
  4ae01a:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4ae020:	cmp    r12,0x18
  4ae024:	mov    rax,QWORD PTR [rsp+0xa8]
  4ae02c:	mov    r13,QWORD PTR [rsp+0x60]
  4ae031:	mov    r12,QWORD PTR [rsp+0x68]
  4ae036:	jne    4add70 
  4ae03c:	mov    r14,QWORD PTR [rsp+0x88]
  4ae044:	mov    QWORD PTR [rsp+0x18],r14
  4ae049:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae051:	mov    QWORD PTR [rsp+0x20],rdx
  4ae056:	mov    rax,QWORD PTR [rsp+0x8]
  4ae05b:	mov    QWORD PTR [rsp+0x30],rax
  4ae060:	mov    r12,QWORD PTR [rsp+0x80]
  4ae068:	mov    QWORD PTR [rsp+0x28],r12
  4ae06d:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae072:	mov    QWORD PTR [rsp+0x40],rcx
  4ae077:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae07c:	mov    QWORD PTR [rsp+0x38],rsi
  4ae081:	mov    QWORD PTR [rsp+0x48],0x1
  4ae08a:	mov    QWORD PTR [rsp+0x50],0x0
  4ae093:	mov    eax,0x1
  4ae098:	mov    QWORD PTR [rsp+0x98],rax
  4ae0a0:	jmp    4ae194 
  4ae0a5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae0b0:	xor    edi,edi
  4ae0b2:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae0b7:	mov    esi,DWORD PTR [rsp+0x74]
  4ae0bb:	test   rdx,rdx
  4ae0be:	jne    4ae1e2 
  4ae0c4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae0d0:	test   r8,r8
  4ae0d3:	jne    4ae204 
  4ae0d9:	test   rcx,rcx
  4ae0dc:	jne    4ae229 
  4ae0e2:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae0e7:	test   rdx,rdx
  4ae0ea:	jne    4ae258 
  4ae0f0:	jmp    4ad865 
  4ae0f5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae100:	mov    r14,QWORD PTR [rsp+0x88]
  4ae108:	mov    QWORD PTR [rsp+0x18],r14
  4ae10d:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae115:	mov    QWORD PTR [rsp+0x20],rdx
  4ae11a:	mov    rax,QWORD PTR [rsp+0x8]
  4ae11f:	mov    QWORD PTR [rsp+0x30],rax
  4ae124:	mov    r12,QWORD PTR [rsp+0x80]
  4ae12c:	mov    QWORD PTR [rsp+0x28],r12
  4ae131:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae136:	mov    QWORD PTR [rsp+0x40],rcx
  4ae13b:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae140:	mov    QWORD PTR [rsp+0x38],rsi
  4ae145:	mov    rdi,QWORD PTR [rsp+0x140]
  4ae14d:	jmp    4ae194 
  4ae14f:	mov    r14,QWORD PTR [rsp+0x88]
  4ae157:	mov    QWORD PTR [rsp+0x18],r14
  4ae15c:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae164:	mov    QWORD PTR [rsp+0x20],rdx
  4ae169:	mov    rax,QWORD PTR [rsp+0x8]
  4ae16e:	mov    QWORD PTR [rsp+0x30],rax
  4ae173:	mov    r12,QWORD PTR [rsp+0x80]
  4ae17b:	mov    QWORD PTR [rsp+0x28],r12
  4ae180:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae185:	mov    QWORD PTR [rsp+0x40],rcx
  4ae18a:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae18f:	mov    QWORD PTR [rsp+0x38],rsi
  4ae194:	mov    DWORD PTR [rsp+0xc8],r10d
  4ae19c:	mov    DWORD PTR [rsp+0xd8],r11d
  4ae1a4:	mov    DWORD PTR [rsp+0xe8],ebp
  4ae1ab:	mov    DWORD PTR [rsp+0xf8],r8d
  4ae1b3:	mov    QWORD PTR [rsp+0x60],rsi
  4ae1b8:	mov    esi,DWORD PTR [rsp+0x74]
  4ae1bc:	mov    r13,QWORD PTR [rsp+0x130]
  4ae1c4:	mov    r11,QWORD PTR [rsp+0x150]
  4ae1cc:	mov    rbp,QWORD PTR [rsp+0x148]
  4ae1d4:	mov    r8,QWORD PTR [rsp+0x8]
  4ae1d9:	test   rdx,rdx
  4ae1dc:	je     4ae0d0 
  4ae1e2:	mov    rax,rdx
  4ae1e5:	sub    rax,rdi
  4ae1e8:	jb     4ae49f 
  4ae1ee:	add    r14,rdi
  4ae1f1:	mov    QWORD PTR [rsp+0x18],r14
  4ae1f6:	mov    QWORD PTR [rsp+0x20],rax
  4ae1fb:	test   r8,r8
  4ae1fe:	je     4ae0d9 
  4ae204:	mov    rax,r8
  4ae207:	mov    rdx,r8
  4ae20a:	sub    rax,rdi
  4ae20d:	jb     4ae49f 
  4ae213:	add    r12,rdi
  4ae216:	mov    QWORD PTR [rsp+0x28],r12
  4ae21b:	mov    QWORD PTR [rsp+0x30],rax
  4ae220:	test   rcx,rcx
  4ae223:	je     4ae0e2 
  4ae229:	mov    rax,rcx
  4ae22c:	mov    rdx,rcx
  4ae22f:	sub    rax,rdi
  4ae232:	jb     4ae49f 
  4ae238:	mov    rcx,QWORD PTR [rsp+0x60]
  4ae23d:	add    rcx,rdi
  4ae240:	mov    QWORD PTR [rsp+0x38],rcx
  4ae245:	mov    QWORD PTR [rsp+0x40],rax
  4ae24a:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae24f:	test   rdx,rdx
  4ae252:	je     4ad865 
  4ae258:	mov    rax,rdx
  4ae25b:	sub    rax,rdi
  4ae25e:	jb     4ae49f 
  4ae264:	mov    r14,QWORD PTR [rsp+0x98]
  4ae26c:	add    r14,rdi
  4ae26f:	mov    QWORD PTR [rsp+0x48],r14
  4ae274:	mov    QWORD PTR [rsp+0x50],rax
  4ae279:	jmp    4ad865 
  4ae27e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ae286:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ae28e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ae296:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ae29e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ae2a6:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ae2ae:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ae2b6:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ae2be:	mov    QWORD PTR [rsp+0x240],0x0
  4ae2ca:	xor    r12d,r12d
  4ae2cd:	jmp    4ae2dd 
  4ae2cf:	nop
  4ae2d0:	inc    r12
  4ae2d3:	cmp    r12,0x4
  4ae2d7:	je     4ae48d 
  4ae2dd:	mov    rax,r12
  4ae2e0:	shl    rax,0x4
  4ae2e4:	lea    rdx,[rsp+0x200]
  4ae2ec:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ae2f0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ae2f4:	mov    QWORD PTR [rsp+0xb8],r12
  4ae2fc:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ae301:	cmp    r8,0x40
  4ae305:	jb     4ae3c0 
  4ae30b:	mov    rsi,QWORD PTR [r15+0x2b0]
  4ae312:	add    rsi,QWORD PTR [r15+0x270]
  4ae319:	mov    rdi,r8
  4ae31c:	shr    rdi,0x2
  4ae320:	cmp    rsi,rdi
  4ae323:	ja     4ae3c9 
  4ae329:	cmp    QWORD PTR [r15+0x298],0x0
  4ae331:	jne    4ae3c9 
  4ae337:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ae33f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ae347:	cmp    rdi,rbx
  4ae34a:	jae    4ae503 
  4ae350:	shl    rdi,0x4
  4ae354:	mov    rax,QWORD PTR [rsp+0xa0]
  4ae35c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4ae360:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4ae365:	mov    rcx,rdx
  4ae368:	sub    rcx,r8
  4ae36b:	lea    rax,[rsp+0x120]
  4ae373:	mov    QWORD PTR [rsp+0x1d0],rax
  4ae37b:	lea    rax,[rsp+0xb8]
  4ae383:	mov    QWORD PTR [rsp+0x1d8],rax
  4ae38b:	lea    rax,[rsp+0x1c8]
  4ae393:	mov    QWORD PTR [rsp+0x1e0],rax
  4ae39b:	mov    QWORD PTR [rsp+0x1e8],r15
  4ae3a3:	mov    rdi,r15
  4ae3a6:	lea    r8,[rsp+0x1d0]
  4ae3ae:	lea    r9,[rip+0x1d96fb]        # 687ab0 
  4ae3b5:	call   6003c0 
  4ae3ba:	jmp    4ae2d0 
  4ae3bf:	nop
  4ae3c0:	test   r8,r8
  4ae3c3:	je     4ae2d0 
  4ae3c9:	add    rax,rsp
  4ae3cc:	add    rax,0x18
  4ae3d0:	mov    rsi,QWORD PTR [rax]
  4ae3d3:	mov    r9d,0x1
  4ae3d9:	nop    DWORD PTR [rax+0x0]
  4ae3e0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ae3e6:	movzx  eax,WORD PTR [rcx+rax*2]
  4ae3ea:	add    rax,QWORD PTR [rcx+0x208]
  4ae3f1:	mov    edx,edx
  4ae3f3:	mov    edx,DWORD PTR [rax+rdx*4]
  4ae3f6:	cmp    edx,DWORD PTR [r15+0x218]
  4ae3fd:	jb     4ae47c 
  4ae3ff:	mov    rax,QWORD PTR [rsp+0xb8]
  4ae407:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ae40f:	cmp    rdi,rbx
  4ae412:	jae    4ae4c4 
  4ae418:	mov    r10,rdi
  4ae41b:	shl    r10,0x4
  4ae41f:	mov    r11,QWORD PTR [rsp+0xa0]
  4ae427:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4ae42c:	shl    rax,0x4
  4ae430:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4ae435:	mov    r14,QWORD PTR [rsp+0x120]
  4ae43d:	mov    r11,QWORD PTR [rsp+0x128]
  4ae445:	mov    rax,QWORD PTR [r14+rdi*8]
  4ae449:	lea    r13,[rax+0x1]
  4ae44d:	mov    QWORD PTR [r14+rdi*8],r13
  4ae451:	cmp    rax,0x18
  4ae455:	jae    4ae4af 
  4ae457:	sub    r10d,ebp
  4ae45a:	add    r10d,r9d
  4ae45d:	lea    rdi,[rdi+rdi*2]
  4ae461:	shl    rdi,0x6
  4ae465:	add    r11,rdi
  4ae468:	mov    DWORD PTR [r11+rax*8],edx
  4ae46c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ae472:	cmp    r13,0x18
  4ae476:	je     4ae2d0 
  4ae47c:	cmp    r8,r9
  4ae47f:	je     4ae2d0 
  4ae485:	inc    r9
  4ae488:	jmp    4ae3e0 
  4ae48d:	add    rsp,0x248
  4ae494:	pop    rbx
  4ae495:	pop    r12
  4ae497:	pop    r13
  4ae499:	pop    r14
  4ae49b:	pop    r15
  4ae49d:	pop    rbp
  4ae49e:	ret
  4ae49f:	lea    rcx,[rip+0x1d9512]        # 6879b8 
  4ae4a6:	mov    rsi,rdx
  4ae4a9:	call   QWORD PTR [rip+0x1e23c9]        # 690878 
  4ae4af:	lea    rdx,[rip+0x1db432]        # 6898e8 
  4ae4b6:	mov    esi,0x18
  4ae4bb:	mov    rdi,rax
  4ae4be:	call   QWORD PTR [rip+0x1e237c]        # 690840 
  4ae4c4:	lea    rdx,[rip+0x1db38d]        # 689858 
  4ae4cb:	mov    rsi,rbx
  4ae4ce:	call   QWORD PTR [rip+0x1e236c]        # 690840 
  4ae4d4:	lea    rdx,[rip+0x1db40d]        # 6898e8 
  4ae4db:	mov    esi,0x18
  4ae4e0:	mov    rdi,rcx
  4ae4e3:	call   QWORD PTR [rip+0x1e2357]        # 690840 
  4ae4e9:	mov    QWORD PTR [rsp+0x58],r14
  4ae4ee:	lea    rdx,[rip+0x1db363]        # 689858 
  4ae4f5:	mov    rdi,QWORD PTR [rsp+0x58]
  4ae4fa:	mov    rsi,rbx
  4ae4fd:	call   QWORD PTR [rip+0x1e233d]        # 690840 
  4ae503:	lea    rdx,[rip+0x1d94c6]        # 6879d0 
  4ae50a:	mov    rsi,rbx
  4ae50d:	call   QWORD PTR [rip+0x1e232d]        # 690840 
  4ae513:	lea    r8,[rip+0x1de4ee]        # 68ca08 
  4ae51a:	mov    rsi,rcx
  4ae51d:	mov    rdx,rax
  4ae520:	call   QWORD PTR [rip+0x1e24b2]        # 6909d8 
  4ae526:	lea    r8,[rip+0x1de4f3]        # 68ca20 
  4ae52d:	mov    rsi,rcx
  4ae530:	call   QWORD PTR [rip+0x1e24a2]        # 6909d8 
