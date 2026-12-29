
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ad820 :
  4ad820:	push   rbp
  4ad821:	push   r15
  4ad823:	push   r14
  4ad825:	push   r13
  4ad827:	push   r12
  4ad829:	push   rbx
  4ad82a:	sub    rsp,0x258
  4ad831:	mov    rbx,rcx
  4ad834:	mov    r14,rdx
  4ad837:	mov    QWORD PTR [rsp+0x98],r8
  4ad83f:	mov    QWORD PTR [rsp+0x130],r8
  4ad847:	mov    QWORD PTR [rsp+0x150],r9
  4ad84f:	mov    QWORD PTR [rsp+0x138],r9
  4ad857:	mov    QWORD PTR [rsp+0xd0],rdi
  4ad85f:	mov    QWORD PTR [rsp+0xd8],0x0
  4ad86b:	mov    QWORD PTR [rsp+0xe0],rdi
  4ad873:	mov    QWORD PTR [rsp+0xe8],0x0
  4ad87f:	mov    QWORD PTR [rsp+0xf0],rdi
  4ad887:	mov    QWORD PTR [rsp+0xf8],0x0
  4ad893:	mov    QWORD PTR [rsp+0x70],rdi
  4ad898:	mov    QWORD PTR [rsp+0x100],rdi
  4ad8a0:	mov    QWORD PTR [rsp+0x108],0x0
  4ad8ac:	pxor   xmm0,xmm0
  4ad8b0:	movdqa XMMWORD PTR [rsp+0x120],xmm0
  4ad8b9:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ad8c2:	mov    QWORD PTR [rsp+0x18],0x1
  4ad8cb:	mov    QWORD PTR [rsp+0x20],0x0
  4ad8d4:	mov    QWORD PTR [rsp+0x28],0x1
  4ad8dd:	mov    QWORD PTR [rsp+0x30],0x0
  4ad8e6:	mov    QWORD PTR [rsp+0x38],0x1
  4ad8ef:	mov    QWORD PTR [rsp+0x40],0x0
  4ad8f8:	mov    QWORD PTR [rsp+0x48],0x1
  4ad901:	mov    QWORD PTR [rsp+0x50],0x0
  4ad90a:	mov    r12,rcx
  4ad90d:	shl    r12,0x4
  4ad911:	add    r12,rdx
  4ad914:	xor    r13d,r13d
  4ad917:	mov    rbp,rdx
  4ad91a:	mov    DWORD PTR [rsp+0xac],esi
  4ad921:	mov    QWORD PTR [rsp+0x148],r12
  4ad929:	mov    QWORD PTR [rsp+0x140],rdx
  4ad931:	mov    QWORD PTR [rsp+0x10],rcx
  4ad936:	test   sil,0x1
  4ad93a:	je     4adb60 
  4ad940:	mov    eax,0x4
  4ad945:	xor    r15d,r15d
  4ad948:	lea    r8,[r15*8+0x4]
  4ad950:	inc    r15
  4ad953:	neg    rax
  4ad956:	cs nop WORD PTR [rax+rax*1+0x0]
  4ad960:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ad966:	je     4ad993 
  4ad968:	add    r8,0x8
  4ad96c:	lea    rcx,[rax+r15*1]
  4ad970:	inc    rcx
  4ad973:	inc    r15
  4ad976:	cmp    rcx,0x1
  4ad97a:	jne    4ad960 
  4ad97c:	jmp    4adc40 
  4ad981:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad990:	inc    r13
  4ad993:	cmp    rbp,r12
  4ad996:	je     4ae345 
  4ad99c:	mov    rax,rbp
  4ad99f:	add    rbp,0x10
  4ad9a3:	mov    rcx,QWORD PTR [rax+0x8]
  4ad9a7:	lea    rdx,[rcx-0x1]
  4ad9ab:	cmp    rdx,0xffe
  4ad9b2:	ja     4ad990 
  4ad9b4:	mov    rdi,QWORD PTR [rax]
  4ad9b7:	cmp    BYTE PTR [rdi],0x0
  4ad9ba:	js     4adb5b 
  4ad9c0:	mov    edx,ecx
  4ad9c2:	and    edx,0xfc0
  4ad9c8:	lea    r9,[rdi+rdx*1]
  4ad9cc:	test   rdx,rdx
  4ad9cf:	je     4ada22 
  4ad9d1:	xor    eax,eax
  4ad9d3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad9e0:	lea    r10,[rdi+rax*1]
  4ad9e4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ad9e9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ad9ef:	por    xmm1,xmm0
  4ad9f3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ad9f9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ad9ff:	por    xmm2,xmm0
  4ada03:	por    xmm2,xmm1
  4ada07:	pmovmskb r11d,xmm2
  4ada0c:	test   r11d,r11d
  4ada0f:	jne    4adb00 
  4ada15:	add    rax,0x40
  4ada19:	add    r10,0x40
  4ada1d:	cmp    r10,r9
  4ada20:	jne    4ad9e0 
  4ada22:	mov    rax,rcx
  4ada25:	and    rax,0x38
  4ada29:	movabs r11,0x8080808080808080
  4ada33:	je     4ada53 
  4ada35:	xor    r10d,r10d
  4ada38:	nop    DWORD PTR [rax+rax*1+0x0]
  4ada40:	test   QWORD PTR [r9+r10*1],r11
  4ada44:	jne    4adad7 
  4ada4a:	add    r10,0x8
  4ada4e:	cmp    rax,r10
  4ada51:	jne    4ada40 
  4ada53:	mov    r10d,ecx
  4ada56:	and    r10d,0x7
  4ada5a:	je     4ad990 
  4ada60:	cmp    BYTE PTR [r9+rax*1],0x0
  4ada65:	js     4adad7 
  4ada67:	cmp    r10d,0x1
  4ada6b:	je     4ad990 
  4ada71:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ada77:	js     4adad7 
  4ada79:	cmp    r10d,0x2
  4ada7d:	je     4ad990 
  4ada83:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ada89:	js     4adad7 
  4ada8b:	cmp    r10d,0x3
  4ada8f:	je     4ad990 
  4ada95:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ada9b:	js     4adad7 
  4ada9d:	cmp    r10d,0x4
  4adaa1:	je     4ad990 
  4adaa7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4adaad:	js     4adad7 
  4adaaf:	cmp    r10d,0x5
  4adab3:	je     4ad990 
  4adab9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4adabf:	js     4adad7 
  4adac1:	cmp    r10d,0x6
  4adac5:	je     4ad990 
  4adacb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4adad1:	jns    4ad990 
  4adad7:	test   rdx,rdx
  4adada:	je     4adaeb 
  4adadc:	cmp    rdx,rcx
  4adadf:	je     4adaeb 
  4adae1:	cmp    BYTE PTR [r9],0xc0
  4adae5:	jl     4ae621 
  4adaeb:	and    ecx,0x3f
  4adaee:	mov    r10,r9
  4adaf1:	jmp    4adb1e 
  4adaf3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adb00:	test   rax,rax
  4adb03:	je     4adb1b 
  4adb05:	cmp    rcx,rax
  4adb08:	jbe    4adb15 
  4adb0a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4adb0e:	jge    4adb1b 
  4adb10:	jmp    4ae60e 
  4adb15:	jne    4ae60e 
  4adb1b:	sub    rcx,rax
  4adb1e:	mov    QWORD PTR [rsp+r8*2+0xd0],0x0
  4adb2a:	mov    QWORD PTR [rsp+r15*8+0x108],r13
  4adb32:	inc    r13
  4adb35:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4adb3a:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4adb3f:	cmp    r15,0x5
  4adb43:	mov    eax,0x4
  4adb48:	cmovae rax,r15
  4adb4c:	cmp    r15,0x3
  4adb50:	jbe    4ad948 
  4adb56:	jmp    4adc40 
  4adb5b:	mov    r10,rdi
  4adb5e:	jmp    4adb1e 
  4adb60:	mov    edx,0x4
  4adb65:	xor    eax,eax
  4adb67:	lea    rcx,[rax*8+0x4]
  4adb6f:	inc    rax
  4adb72:	neg    rdx
  4adb75:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adb80:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4adb86:	je     4adbb0 
  4adb88:	add    rcx,0x8
  4adb8c:	lea    rdi,[rdx+rax*1]
  4adb90:	inc    rdi
  4adb93:	inc    rax
  4adb96:	cmp    rdi,0x1
  4adb9a:	jne    4adb80 
  4adb9c:	jmp    4adc40 
  4adba1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adbb0:	cmp    rbp,r12
  4adbb3:	je     4ae345 
  4adbb9:	mov    r9,r13
  4adbbc:	mov    rdi,rbp
  4adbbf:	nop
  4adbc0:	mov    rdx,QWORD PTR [rdi+0x8]
  4adbc4:	lea    r8,[rdx-0x1]
  4adbc8:	cmp    r8,0xffe
  4adbcf:	jbe    4adbf0 
  4adbd1:	add    rdi,0x10
  4adbd5:	inc    r9
  4adbd8:	cmp    rdi,r12
  4adbdb:	jne    4adbc0 
  4adbdd:	jmp    4ae345 
  4adbe2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adbf0:	mov    r8,QWORD PTR [rdi]
  4adbf3:	lea    r13,[r9+0x1]
  4adbf7:	mov    QWORD PTR [rsp+rcx*2+0xd0],0x0
  4adc03:	mov    QWORD PTR [rsp+rax*8+0x108],r9
  4adc0b:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4adc10:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4adc15:	cmp    rax,0x5
  4adc19:	mov    edx,0x4
  4adc1e:	cmovae rdx,rax
  4adc22:	lea    rbp,[rdi+0x10]
  4adc26:	cmp    rax,0x3
  4adc2a:	jbe    4adb67 
  4adc30:	inc    r9
  4adc33:	add    rdi,0x10
  4adc37:	mov    r13,r9
  4adc3a:	mov    rbp,rdi
  4adc3d:	nop    DWORD PTR [rax]
  4adc40:	mov    r11,QWORD PTR [rsp+0x18]
  4adc45:	mov    rdx,QWORD PTR [rsp+0x20]
  4adc4a:	mov    r10,QWORD PTR [rsp+0x28]
  4adc4f:	mov    r8,QWORD PTR [rsp+0x30]
  4adc54:	mov    r9,QWORD PTR [rsp+0x38]
  4adc59:	mov    rcx,QWORD PTR [rsp+0x40]
  4adc5e:	mov    rax,QWORD PTR [rsp+0x48]
  4adc63:	mov    QWORD PTR [rsp+0xa0],rax
  4adc6b:	cmp    rdx,r8
  4adc6e:	mov    rdi,r8
  4adc71:	cmovb  rdi,rdx
  4adc75:	mov    rax,QWORD PTR [rsp+0x50]
  4adc7a:	cmp    rdi,rcx
  4adc7d:	cmovae rdi,rcx
  4adc81:	cmp    rdi,rax
  4adc84:	cmovae rdi,rax
  4adc88:	test   rdi,rdi
  4adc8b:	je     4ae1d0 
  4adc91:	mov    QWORD PTR [rsp+0x8],r8
  4adc96:	mov    QWORD PTR [rsp+0x60],rcx
  4adc9b:	mov    QWORD PTR [rsp+0x160],rbp
  4adca3:	mov    QWORD PTR [rsp+0x168],r13
  4adcab:	mov    r15,QWORD PTR [rsp+0x110]
  4adcb3:	mov    rbx,QWORD PTR [rsp+0x118]
  4adcbb:	mov    rcx,r15
  4adcbe:	shl    rcx,0x4
  4adcc2:	add    rcx,r14
  4adcc5:	mov    QWORD PTR [rsp+0x1b8],rcx
  4adccd:	mov    rcx,rbx
  4adcd0:	shl    rcx,0x4
  4adcd4:	add    rcx,r14
  4adcd7:	mov    QWORD PTR [rsp+0x1a8],rcx
  4adcdf:	mov    r12,QWORD PTR [rsp+0x120]
  4adce7:	mov    rcx,r12
  4adcea:	shl    rcx,0x4
  4adcee:	add    rcx,r14
  4adcf1:	mov    QWORD PTR [rsp+0x198],rcx
  4adcf9:	mov    r13,QWORD PTR [rsp+0x128]
  4add01:	mov    rcx,r13
  4add04:	shl    rcx,0x4
  4add08:	add    rcx,r14
  4add0b:	mov    QWORD PTR [rsp+0x188],rcx
  4add13:	mov    r8,rdi
  4add16:	mov    rdi,QWORD PTR [rsp+0x70]
  4add1b:	mov    rsi,QWORD PTR [rdi+0x210]
  4add22:	mov    ecx,DWORD PTR [rdi+0x218]
  4add28:	sub    rsi,rcx
  4add2b:	shl    rsi,0x2
  4add2f:	add    rsi,QWORD PTR [rdi+0x208]
  4add36:	mov    QWORD PTR [rsp+0x68],r15
  4add3b:	lea    rdi,[r15+r15*2]
  4add3f:	shl    rdi,0x6
  4add43:	mov    rcx,QWORD PTR [rsp+0x150]
  4add4b:	add    rdi,rcx
  4add4e:	mov    QWORD PTR [rsp+0x1a0],rdi
  4add56:	mov    QWORD PTR [rsp+0xb8],rbx
  4add5e:	lea    rdi,[rbx+rbx*2]
  4add62:	shl    rdi,0x6
  4add66:	add    rdi,rcx
  4add69:	mov    QWORD PTR [rsp+0x190],rdi
  4add71:	mov    QWORD PTR [rsp+0x1b0],r12
  4add79:	lea    rdi,[r12+r12*2]
  4add7d:	shl    rdi,0x6
  4add81:	add    rdi,rcx
  4add84:	mov    QWORD PTR [rsp+0x180],rdi
  4add8c:	mov    QWORD PTR [rsp+0xc0],r13
  4add94:	lea    rdi,[r13*2+0x0]
  4add9c:	add    rdi,r13
  4add9f:	shl    rdi,0x6
  4adda3:	add    rdi,rcx
  4adda6:	mov    QWORD PTR [rsp+0x178],rdi
  4addae:	mov    QWORD PTR [rsp+0x158],r8
  4addb6:	neg    r8
  4addb9:	mov    QWORD PTR [rsp+0x1c0],r8
  4addc1:	neg    eax
  4addc3:	movzx  eax,ax
  4addc6:	mov    QWORD PTR [rsp+0x170],rax
  4addce:	mov    rbx,QWORD PTR [rsp+0xd8]
  4addd6:	mov    r14,QWORD PTR [rsp+0xe8]
  4addde:	mov    r12,QWORD PTR [rsp+0xf8]
  4adde6:	mov    rcx,QWORD PTR [rsp+0x108]
  4addee:	mov    QWORD PTR [rsp+0x78],rcx
  4addf3:	mov    edi,0x1
  4addf8:	mov    QWORD PTR [rsp+0x80],r9
  4ade00:	mov    QWORD PTR [rsp+0x88],r10
  4ade08:	mov    QWORD PTR [rsp+0x90],r11
  4ade10:	mov    QWORD PTR [rsp+0x58],rdx
  4ade15:	mov    QWORD PTR [rsp+0xb0],rdx
  4ade1d:	mov    QWORD PTR [rsp+0x1d0],r11
  4ade25:	mov    QWORD PTR [rsp+0x1c8],r10
  4ade2d:	jmp    4ade67 
  4ade2f:	nop
  4ade30:	test   r9b,r9b
  4ade33:	jne    4ae205 
  4ade39:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4ade41:	add    rcx,rdi
  4ade44:	inc    rcx
  4ade47:	inc    rdi
  4ade4a:	cmp    rcx,0x1
  4ade4e:	mov    r9,r11
  4ade51:	mov    r10,QWORD PTR [rsp+0x1c8]
  4ade59:	mov    r11,QWORD PTR [rsp+0x1d0]
  4ade61:	je     4ae180 
  4ade67:	movzx  ecx,BYTE PTR [r11+rdi*1-0x1]
  4ade6d:	movzx  edx,BYTE PTR [r10+rdi*1-0x1]
  4ade73:	mov    r11,r9
  4ade76:	movzx  r15d,BYTE PTR [r9+rdi*1-0x1]
  4ade7c:	mov    r8,QWORD PTR [rsp+0xa0]
  4ade84:	movzx  ebp,BYTE PTR [r8+rdi*1-0x1]
  4ade8a:	mov    r8,QWORD PTR [rsp+0x70]
  4ade8f:	movzx  ecx,WORD PTR [r8+rcx*2]
  4ade94:	add    rcx,rsi
  4ade97:	mov    r9d,DWORD PTR [rcx+rbx*4]
  4ade9b:	movsxd rbx,r9d
  4ade9e:	movzx  ecx,WORD PTR [r8+rdx*2]
  4adea3:	add    rcx,rsi
  4adea6:	mov    r10d,DWORD PTR [rcx+r14*4]
  4adeaa:	movsxd r14,r10d
  4adead:	movzx  ecx,WORD PTR [r8+r15*2]
  4adeb2:	add    rcx,rsi
  4adeb5:	mov    r13d,DWORD PTR [rcx+r12*4]
  4adeb9:	movsxd r12,r13d
  4adebc:	movzx  ecx,WORD PTR [r8+rbp*2]
  4adec1:	add    rcx,rsi
  4adec4:	mov    rax,QWORD PTR [rsp+0x78]
  4adec9:	mov    ebp,DWORD PTR [rcx+rax*4]
  4adecc:	mov    eax,r10d
  4adecf:	or     eax,r9d
  4aded2:	or     eax,r13d
  4aded5:	or     eax,ebp
  4aded7:	movsxd rax,ebp
  4adeda:	mov    QWORD PTR [rsp+0x78],rax
  4adedf:	jns    4ade39 
  4adee5:	test   r9d,r9d
  4adee8:	mov    rcx,QWORD PTR [rsp+0x68]
  4adeed:	js     4adf08 
  4adeef:	xor    r9d,r9d
  4adef2:	mov    rax,QWORD PTR [rsp+0xb8]
  4adefa:	test   r10d,r10d
  4adefd:	jns    4ae010 
  4adf03:	jmp    4adf9c 
  4adf08:	cmp    rcx,QWORD PTR [rsp+0x10]
  4adf0d:	jae    4ae5e7 
  4adf13:	mov    rax,QWORD PTR [rsp+0x1b8]
  4adf1b:	mov    rdx,QWORD PTR [rax+0x8]
  4adf1f:	mov    r8,QWORD PTR [rsp+0x98]
  4adf27:	mov    rax,rcx
  4adf2a:	mov    rcx,QWORD PTR [r8+rcx*8]
  4adf2e:	lea    r15,[rcx+0x1]
  4adf32:	mov    QWORD PTR [r8+rax*8],r15
  4adf36:	cmp    rcx,0x18
  4adf3a:	jae    4ae5b1 
  4adf40:	sub    edx,DWORD PTR [rsp+0xb0]
  4adf47:	add    edx,edi
  4adf49:	mov    rax,QWORD PTR [rsp+0x1a0]
  4adf51:	mov    DWORD PTR [rax+rcx*8],r9d
  4adf55:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4adf5a:	cmp    r15,0x18
  4adf5e:	mov    rax,QWORD PTR [rsp+0xb8]
  4adf66:	jne    4adf94 
  4adf68:	mov    r9b,0x1
  4adf6b:	mov    ecx,0x1
  4adf70:	mov    QWORD PTR [rsp+0x90],rcx
  4adf78:	mov    QWORD PTR [rsp+0x58],0x0
  4adf81:	mov    QWORD PTR [rsp+0xb0],0x0
  4adf8d:	test   r10d,r10d
  4adf90:	jns    4ae010 
  4adf92:	jmp    4adf9c 
  4adf94:	xor    r9d,r9d
  4adf97:	test   r10d,r10d
  4adf9a:	jns    4ae010 
  4adf9c:	cmp    rax,QWORD PTR [rsp+0x10]
  4adfa1:	jae    4ae5c6 
  4adfa7:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4adfaf:	mov    rdx,QWORD PTR [rcx+0x8]
  4adfb3:	mov    r8,QWORD PTR [rsp+0x98]
  4adfbb:	mov    rcx,QWORD PTR [r8+rax*8]
  4adfbf:	lea    r15,[rcx+0x1]
  4adfc3:	mov    QWORD PTR [r8+rax*8],r15
  4adfc7:	cmp    rcx,0x17
  4adfcb:	ja     4ae5b1 
  4adfd1:	sub    edx,DWORD PTR [rsp+0x8]
  4adfd5:	add    edx,edi
  4adfd7:	mov    rax,QWORD PTR [rsp+0x190]
  4adfdf:	mov    DWORD PTR [rax+rcx*8],r10d
  4adfe3:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4adfe8:	cmp    r15,0x18
  4adfec:	jne    4ae010 
  4adfee:	mov    r9b,0x1
  4adff1:	mov    eax,0x1
  4adff6:	mov    QWORD PTR [rsp+0x88],rax
  4adffe:	mov    QWORD PTR [rsp+0x8],0x0
  4ae007:	nop    WORD PTR [rax+rax*1+0x0]
  4ae010:	test   r13d,r13d
  4ae013:	mov    r10,QWORD PTR [rsp+0xc0]
  4ae01b:	jns    4ae0a0 
  4ae021:	mov    rax,QWORD PTR [rsp+0x1b0]
  4ae029:	cmp    rax,QWORD PTR [rsp+0x10]
  4ae02e:	jae    4ae5c6 
  4ae034:	mov    rcx,QWORD PTR [rsp+0x198]
  4ae03c:	mov    rdx,QWORD PTR [rcx+0x8]
  4ae040:	mov    r8,QWORD PTR [rsp+0x98]
  4ae048:	mov    rcx,QWORD PTR [r8+rax*8]
  4ae04c:	lea    r10,[rcx+0x1]
  4ae050:	mov    QWORD PTR [r8+rax*8],r10
  4ae054:	cmp    rcx,0x17
  4ae058:	ja     4ae5b1 
  4ae05e:	sub    edx,DWORD PTR [rsp+0x60]
  4ae062:	add    edx,edi
  4ae064:	mov    rax,QWORD PTR [rsp+0x180]
  4ae06c:	mov    DWORD PTR [rax+rcx*8],r13d
  4ae070:	mov    WORD PTR [rax+rcx*8+0x4],dx
  4ae075:	cmp    r10,0x18
  4ae079:	mov    r10,QWORD PTR [rsp+0xc0]
  4ae081:	jne    4ae0a0 
  4ae083:	mov    r9b,0x1
  4ae086:	mov    eax,0x1
  4ae08b:	mov    QWORD PTR [rsp+0x80],rax
  4ae093:	mov    QWORD PTR [rsp+0x60],0x0
  4ae09c:	nop    DWORD PTR [rax+0x0]
  4ae0a0:	test   ebp,ebp
  4ae0a2:	jns    4ade30 
  4ae0a8:	cmp    r10,QWORD PTR [rsp+0x10]
  4ae0ad:	jae    4ae5e2 
  4ae0b3:	mov    rcx,QWORD PTR [rsp+0x188]
  4ae0bb:	mov    rdx,QWORD PTR [rcx+0x8]
  4ae0bf:	mov    r8,QWORD PTR [rsp+0x98]
  4ae0c7:	mov    rcx,QWORD PTR [r8+r10*8]
  4ae0cb:	mov    r15,r10
  4ae0ce:	lea    r10,[rcx+0x1]
  4ae0d2:	mov    QWORD PTR [r8+r15*8],r10
  4ae0d6:	cmp    rcx,0x17
  4ae0da:	ja     4ae5b1 
  4ae0e0:	mov    r8,QWORD PTR [rsp+0x170]
  4ae0e8:	add    edx,r8d
  4ae0eb:	add    edx,edi
  4ae0ed:	mov    r8,QWORD PTR [rsp+0x178]
  4ae0f5:	mov    DWORD PTR [r8+rcx*8],ebp
  4ae0f9:	mov    WORD PTR [r8+rcx*8+0x4],dx
  4ae0ff:	cmp    r10,0x18
  4ae103:	jne    4ade30 
  4ae109:	mov    r11,QWORD PTR [rsp+0x90]
  4ae111:	mov    QWORD PTR [rsp+0x18],r11
  4ae116:	mov    rcx,QWORD PTR [rsp+0x58]
  4ae11b:	mov    QWORD PTR [rsp+0x20],rcx
  4ae120:	mov    rcx,QWORD PTR [rsp+0x8]
  4ae125:	mov    QWORD PTR [rsp+0x30],rcx
  4ae12a:	mov    r10,QWORD PTR [rsp+0x88]
  4ae132:	mov    QWORD PTR [rsp+0x28],r10
  4ae137:	mov    rdx,QWORD PTR [rsp+0x60]
  4ae13c:	mov    QWORD PTR [rsp+0x40],rdx
  4ae141:	mov    r9,QWORD PTR [rsp+0x80]
  4ae149:	mov    QWORD PTR [rsp+0x38],r9
  4ae14e:	mov    QWORD PTR [rsp+0x48],0x1
  4ae157:	mov    QWORD PTR [rsp+0x50],0x0
  4ae160:	mov    ecx,0x1
  4ae165:	mov    QWORD PTR [rsp+0xa0],rcx
  4ae16d:	mov    rcx,rdx
  4ae170:	jmp    4ae24a 
  4ae175:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae180:	mov    r11,QWORD PTR [rsp+0x90]
  4ae188:	mov    QWORD PTR [rsp+0x18],r11
  4ae18d:	mov    rcx,QWORD PTR [rsp+0x58]
  4ae192:	mov    QWORD PTR [rsp+0x20],rcx
  4ae197:	mov    rcx,QWORD PTR [rsp+0x8]
  4ae19c:	mov    QWORD PTR [rsp+0x30],rcx
  4ae1a1:	mov    r10,QWORD PTR [rsp+0x88]
  4ae1a9:	mov    QWORD PTR [rsp+0x28],r10
  4ae1ae:	mov    rcx,QWORD PTR [rsp+0x60]
  4ae1b3:	mov    QWORD PTR [rsp+0x40],rcx
  4ae1b8:	mov    r9,QWORD PTR [rsp+0x80]
  4ae1c0:	mov    QWORD PTR [rsp+0x38],r9
  4ae1c5:	mov    rdi,QWORD PTR [rsp+0x158]
  4ae1cd:	jmp    4ae24a 
  4ae1cf:	nop
  4ae1d0:	xor    edi,edi
  4ae1d2:	test   rdx,rdx
  4ae1d5:	jne    4ae2ae 
  4ae1db:	nop    DWORD PTR [rax+rax*1+0x0]
  4ae1e0:	test   r8,r8
  4ae1e3:	jne    4ae2d0 
  4ae1e9:	test   rcx,rcx
  4ae1ec:	jne    4ae2f5 
  4ae1f2:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae1f7:	test   rdx,rdx
  4ae1fa:	jne    4ae31f 
  4ae200:	jmp    4ad936 
  4ae205:	mov    r11,QWORD PTR [rsp+0x90]
  4ae20d:	mov    QWORD PTR [rsp+0x18],r11
  4ae212:	mov    rcx,QWORD PTR [rsp+0x58]
  4ae217:	mov    QWORD PTR [rsp+0x20],rcx
  4ae21c:	mov    rcx,QWORD PTR [rsp+0x8]
  4ae221:	mov    QWORD PTR [rsp+0x30],rcx
  4ae226:	mov    r10,QWORD PTR [rsp+0x88]
  4ae22e:	mov    QWORD PTR [rsp+0x28],r10
  4ae233:	mov    rcx,QWORD PTR [rsp+0x60]
  4ae238:	mov    QWORD PTR [rsp+0x40],rcx
  4ae23d:	mov    r9,QWORD PTR [rsp+0x80]
  4ae245:	mov    QWORD PTR [rsp+0x38],r9
  4ae24a:	mov    rdx,QWORD PTR [rsp+0x78]
  4ae24f:	mov    QWORD PTR [rsp+0xd8],rbx
  4ae257:	mov    QWORD PTR [rsp+0xe8],r14
  4ae25f:	mov    QWORD PTR [rsp+0xf8],r12
  4ae267:	mov    QWORD PTR [rsp+0x108],rdx
  4ae26f:	mov    esi,DWORD PTR [rsp+0xac]
  4ae276:	mov    r12,QWORD PTR [rsp+0x148]
  4ae27e:	mov    r13,QWORD PTR [rsp+0x168]
  4ae286:	mov    rbp,QWORD PTR [rsp+0x160]
  4ae28e:	mov    rdx,QWORD PTR [rsp+0x58]
  4ae293:	mov    r8,QWORD PTR [rsp+0x8]
  4ae298:	mov    r14,QWORD PTR [rsp+0x140]
  4ae2a0:	mov    rbx,QWORD PTR [rsp+0x10]
  4ae2a5:	test   rdx,rdx
  4ae2a8:	je     4ae1e0 
  4ae2ae:	mov    rax,rdx
  4ae2b1:	sub    rax,rdi
  4ae2b4:	jb     4ae57c 
  4ae2ba:	add    r11,rdi
  4ae2bd:	mov    QWORD PTR [rsp+0x18],r11
  4ae2c2:	mov    QWORD PTR [rsp+0x20],rax
  4ae2c7:	test   r8,r8
  4ae2ca:	je     4ae1e9 
  4ae2d0:	mov    rax,r8
  4ae2d3:	mov    rdx,r8
  4ae2d6:	sub    rax,rdi
  4ae2d9:	jb     4ae57c 
  4ae2df:	add    r10,rdi
  4ae2e2:	mov    QWORD PTR [rsp+0x28],r10
  4ae2e7:	mov    QWORD PTR [rsp+0x30],rax
  4ae2ec:	test   rcx,rcx
  4ae2ef:	je     4ae1f2 
  4ae2f5:	mov    rax,rcx
  4ae2f8:	mov    rdx,rcx
  4ae2fb:	sub    rax,rdi
  4ae2fe:	jb     4ae57c 
  4ae304:	add    r9,rdi
  4ae307:	mov    QWORD PTR [rsp+0x38],r9
  4ae30c:	mov    QWORD PTR [rsp+0x40],rax
  4ae311:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae316:	test   rdx,rdx
  4ae319:	je     4ad936 
  4ae31f:	mov    rax,rdx
  4ae322:	sub    rax,rdi
  4ae325:	jb     4ae57c 
  4ae32b:	mov    rcx,QWORD PTR [rsp+0xa0]
  4ae333:	add    rcx,rdi
  4ae336:	mov    QWORD PTR [rsp+0x48],rcx
  4ae33b:	mov    QWORD PTR [rsp+0x50],rax
  4ae340:	jmp    4ad936 
  4ae345:	movups xmm0,XMMWORD PTR [rsp+0xd0]
  4ae34d:	movups xmm1,XMMWORD PTR [rsp+0xe0]
  4ae355:	movups xmm2,XMMWORD PTR [rsp+0xf0]
  4ae35d:	movups xmm3,XMMWORD PTR [rsp+0x100]
  4ae365:	movups XMMWORD PTR [rsp+0x240],xmm3
  4ae36d:	movups XMMWORD PTR [rsp+0x230],xmm2
  4ae375:	movups XMMWORD PTR [rsp+0x220],xmm1
  4ae37d:	movups XMMWORD PTR [rsp+0x210],xmm0
  4ae385:	mov    QWORD PTR [rsp+0x250],0x0
  4ae391:	xor    r12d,r12d
  4ae394:	jmp    4ae42d 
  4ae399:	mov    rdi,QWORD PTR [rsp+r12*8+0x110]
  4ae3a1:	mov    QWORD PTR [rsp+0x1d8],rdi
  4ae3a9:	cmp    rdi,rbx
  4ae3ac:	jae    4ae5fe 
  4ae3b2:	shl    rdi,0x4
  4ae3b6:	mov    rsi,QWORD PTR [r14+rdi*1]
  4ae3ba:	mov    rdx,QWORD PTR [r14+rdi*1+0x8]
  4ae3bf:	mov    rcx,rdx
  4ae3c2:	sub    rcx,r8
  4ae3c5:	lea    rax,[rsp+0x130]
  4ae3cd:	mov    QWORD PTR [rsp+0x1e0],rax
  4ae3d5:	lea    rax,[rsp+0xc8]
  4ae3dd:	mov    QWORD PTR [rsp+0x1e8],rax
  4ae3e5:	lea    rax,[rsp+0x1d8]
  4ae3ed:	mov    QWORD PTR [rsp+0x1f0],rax
  4ae3f5:	mov    rdi,QWORD PTR [rsp+0x70]
  4ae3fa:	mov    QWORD PTR [rsp+0x1f8],rdi
  4ae402:	lea    r8,[rsp+0x1e0]
  4ae40a:	lea    r9,[rip+0x1e85c7]        # 6969d8 
  4ae411:	call   60f230 
  4ae416:	cs nop WORD PTR [rax+rax*1+0x0]
  4ae420:	inc    r12
  4ae423:	cmp    r12,0x4
  4ae427:	je     4ae56a 
  4ae42d:	mov    rax,r12
  4ae430:	shl    rax,0x4
  4ae434:	lea    rdx,[rsp+0x210]
  4ae43c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ae440:	mov    rdx,QWORD PTR [rdx+rax*1+0x8]
  4ae445:	mov    QWORD PTR [rsp+0xc8],r12
  4ae44d:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ae452:	cmp    r8,0x40
  4ae456:	jb     4ae490 
  4ae458:	mov    rdi,QWORD PTR [rsp+0x70]
  4ae45d:	mov    rsi,QWORD PTR [rdi+0x2b0]
  4ae464:	add    rsi,QWORD PTR [rdi+0x270]
  4ae46b:	mov    rdi,r8
  4ae46e:	shr    rdi,0x2
  4ae472:	cmp    rsi,rdi
  4ae475:	ja     4ae495 
  4ae477:	mov    rsi,QWORD PTR [rsp+0x70]
  4ae47c:	cmp    QWORD PTR [rsi+0x298],0x0
  4ae484:	jne    4ae495 
  4ae486:	jmp    4ae399 
  4ae48b:	nop    DWORD PTR [rax+rax*1+0x0]
  4ae490:	test   r8,r8
  4ae493:	je     4ae420 
  4ae495:	add    rax,rsp
  4ae498:	add    rax,0x18
  4ae49c:	mov    rsi,QWORD PTR [rax]
  4ae49f:	mov    r9d,0x1
  4ae4a5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae4b0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ae4b6:	mov    rdi,QWORD PTR [rcx+0x210]
  4ae4bd:	mov    r10d,DWORD PTR [rcx+0x218]
  4ae4c4:	sub    rdi,r10
  4ae4c7:	shl    rdi,0x2
  4ae4cb:	add    rdi,QWORD PTR [rcx+0x208]
  4ae4d2:	movzx  eax,WORD PTR [rcx+rax*2]
  4ae4d6:	add    rdi,rax
  4ae4d9:	movsxd rdx,DWORD PTR [rdi+rdx*4]
  4ae4dd:	test   rdx,rdx
  4ae4e0:	jns    4ae559 
  4ae4e2:	mov    rax,QWORD PTR [rsp+0xc8]
  4ae4ea:	mov    rdi,QWORD PTR [rsp+rax*8+0x110]
  4ae4f2:	cmp    rdi,rbx
  4ae4f5:	jae    4ae5a1 
  4ae4fb:	mov    r10,rdi
  4ae4fe:	shl    r10,0x4
  4ae502:	mov    r10,QWORD PTR [r14+r10*1+0x8]
  4ae507:	shl    rax,0x4
  4ae50b:	mov    r15,QWORD PTR [rsp+rax*1+0x20]
  4ae510:	mov    rbp,QWORD PTR [rsp+0x130]
  4ae518:	mov    r11,QWORD PTR [rsp+0x138]
  4ae520:	mov    rax,QWORD PTR [rbp+rdi*8+0x0]
  4ae525:	lea    r13,[rax+0x1]
  4ae529:	mov    QWORD PTR [rbp+rdi*8+0x0],r13
  4ae52e:	cmp    rax,0x18
  4ae532:	jae    4ae58c 
  4ae534:	sub    r10d,r15d
  4ae537:	add    r10d,r9d
  4ae53a:	lea    rdi,[rdi+rdi*2]
  4ae53e:	shl    rdi,0x6
  4ae542:	add    r11,rdi
  4ae545:	mov    DWORD PTR [r11+rax*8],edx
  4ae549:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ae54f:	cmp    r13,0x18
  4ae553:	je     4ae420 
  4ae559:	cmp    r8,r9
  4ae55c:	je     4ae420 
  4ae562:	inc    r9
  4ae565:	jmp    4ae4b0 
  4ae56a:	add    rsp,0x258
  4ae571:	pop    rbx
  4ae572:	pop    r12
  4ae574:	pop    r13
  4ae576:	pop    r14
  4ae578:	pop    r15
  4ae57a:	pop    rbp
  4ae57b:	ret
  4ae57c:	lea    rcx,[rip+0x1e83ad]        # 696930 
  4ae583:	mov    rsi,rdx
  4ae586:	call   QWORD PTR [rip+0x1f16f4]        # 69fc80 
  4ae58c:	lea    rdx,[rip+0x1ea72d]        # 698cc0 
  4ae593:	mov    esi,0x18
  4ae598:	mov    rdi,rax
  4ae59b:	call   QWORD PTR [rip+0x1f16a7]        # 69fc48 
  4ae5a1:	lea    rdx,[rip+0x1ea6a0]        # 698c48 
  4ae5a8:	mov    rsi,rbx
  4ae5ab:	call   QWORD PTR [rip+0x1f1697]        # 69fc48 
  4ae5b1:	lea    rdx,[rip+0x1ea708]        # 698cc0 
  4ae5b8:	mov    esi,0x18
  4ae5bd:	mov    rdi,rcx
  4ae5c0:	call   QWORD PTR [rip+0x1f1682]        # 69fc48 
  4ae5c6:	mov    QWORD PTR [rsp+0x68],rax
  4ae5cb:	lea    rdx,[rip+0x1ea676]        # 698c48 
  4ae5d2:	mov    rdi,QWORD PTR [rsp+0x68]
  4ae5d7:	mov    rsi,QWORD PTR [rsp+0x10]
  4ae5dc:	call   QWORD PTR [rip+0x1f1666]        # 69fc48 
  4ae5e2:	mov    QWORD PTR [rsp+0x68],r10
  4ae5e7:	lea    rdx,[rip+0x1ea65a]        # 698c48 
  4ae5ee:	mov    rdi,QWORD PTR [rsp+0x68]
  4ae5f3:	mov    rsi,QWORD PTR [rsp+0x10]
  4ae5f8:	call   QWORD PTR [rip+0x1f164a]        # 69fc48 
  4ae5fe:	lea    rdx,[rip+0x1e8343]        # 696948 
  4ae605:	mov    rsi,rbx
  4ae608:	call   QWORD PTR [rip+0x1f163a]        # 69fc48 
  4ae60e:	lea    r8,[rip+0x1ed7fb]        # 69be10 
  4ae615:	mov    rsi,rcx
  4ae618:	mov    rdx,rax
  4ae61b:	call   QWORD PTR [rip+0x1f17bf]        # 69fde0 
  4ae621:	lea    r8,[rip+0x1ed800]        # 69be28 
  4ae628:	mov    rsi,rcx
  4ae62b:	call   QWORD PTR [rip+0x1f17af]        # 69fde0 
