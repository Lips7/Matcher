
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000004af910 :
  4af910:	push   rbp
  4af911:	push   r15
  4af913:	push   r14
  4af915:	push   r13
  4af917:	push   r12
  4af919:	push   rbx
  4af91a:	sub    rsp,0x248
  4af921:	mov    rbx,rcx
  4af924:	mov    rbp,rdx
  4af927:	mov    r15,rdi
  4af92a:	mov    QWORD PTR [rsp+0xa8],r8
  4af932:	mov    QWORD PTR [rsp+0x120],r8
  4af93a:	mov    QWORD PTR [rsp+0x138],r9
  4af942:	mov    QWORD PTR [rsp+0x128],r9
  4af94a:	mov    QWORD PTR [rsp+0xc0],rdi
  4af952:	mov    DWORD PTR [rsp+0xc8],0x0
  4af95d:	mov    QWORD PTR [rsp+0xd0],rdi
  4af965:	mov    DWORD PTR [rsp+0xd8],0x0
  4af970:	mov    QWORD PTR [rsp+0xe0],rdi
  4af978:	mov    DWORD PTR [rsp+0xe8],0x0
  4af983:	mov    QWORD PTR [rsp+0xf0],rdi
  4af98b:	mov    DWORD PTR [rsp+0xf8],0x0
  4af996:	pxor   xmm0,xmm0
  4af99a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4af9a3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4af9ac:	mov    QWORD PTR [rsp+0x18],0x1
  4af9b5:	mov    QWORD PTR [rsp+0x20],0x0
  4af9be:	mov    QWORD PTR [rsp+0x28],0x1
  4af9c7:	mov    QWORD PTR [rsp+0x30],0x0
  4af9d0:	mov    QWORD PTR [rsp+0x38],0x1
  4af9d9:	mov    QWORD PTR [rsp+0x40],0x0
  4af9e2:	mov    QWORD PTR [rsp+0x48],0x1
  4af9eb:	mov    QWORD PTR [rsp+0x50],0x0
  4af9f4:	mov    r13,rcx
  4af9f7:	shl    r13,0x4
  4af9fb:	add    r13,rdx
  4af9fe:	xor    r11d,r11d
  4afa01:	mov    QWORD PTR [rsp+0xa0],rdx
  4afa09:	mov    DWORD PTR [rsp+0x74],esi
  4afa0d:	mov    QWORD PTR [rsp+0x130],r13
  4afa15:	test   sil,0x1
  4afa19:	je     4afc50 
  4afa1f:	mov    eax,0x4
  4afa24:	xor    r12d,r12d
  4afa27:	movabs rsi,0x8080808080808080
  4afa31:	lea    r8,[r12*8+0x4]
  4afa39:	inc    r12
  4afa3c:	neg    rax
  4afa3f:	nop
  4afa40:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4afa46:	je     4afa73 
  4afa48:	add    r8,0x8
  4afa4c:	lea    rcx,[rax+r12*1]
  4afa50:	inc    rcx
  4afa53:	inc    r12
  4afa56:	cmp    rcx,0x1
  4afa5a:	jne    4afa40 
  4afa5c:	jmp    4afd30 
  4afa61:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afa70:	inc    r11
  4afa73:	cmp    rbp,r13
  4afa76:	je     4b042e 
  4afa7c:	mov    rax,rbp
  4afa7f:	add    rbp,0x10
  4afa83:	mov    rcx,QWORD PTR [rax+0x8]
  4afa87:	lea    rdx,[rcx-0x1]
  4afa8b:	cmp    rdx,0xffe
  4afa92:	ja     4afa70 
  4afa94:	mov    rdi,QWORD PTR [rax]
  4afa97:	cmp    BYTE PTR [rdi],0x0
  4afa9a:	js     4afc3e 
  4afaa0:	mov    r14,r11
  4afaa3:	mov    edx,ecx
  4afaa5:	and    edx,0xfc0
  4afaab:	lea    r9,[rdi+rdx*1]
  4afaaf:	test   rdx,rdx
  4afab2:	je     4afb02 
  4afab4:	xor    eax,eax
  4afab6:	cs nop WORD PTR [rax+rax*1+0x0]
  4afac0:	lea    r10,[rdi+rax*1]
  4afac4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4afac9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4afacf:	por    xmm1,xmm0
  4afad3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4afad9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4afadf:	por    xmm2,xmm0
  4afae3:	por    xmm2,xmm1
  4afae7:	pmovmskb r11d,xmm2
  4afaec:	test   r11d,r11d
  4afaef:	jne    4afbe0 
  4afaf5:	add    rax,0x40
  4afaf9:	add    r10,0x40
  4afafd:	cmp    r10,r9
  4afb00:	jne    4afac0 
  4afb02:	mov    rax,rcx
  4afb05:	and    rax,0x38
  4afb09:	mov    r11,r14
  4afb0c:	je     4afb33 
  4afb0e:	xor    r10d,r10d
  4afb11:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afb20:	test   QWORD PTR [r9+r10*1],rsi
  4afb24:	jne    4afbb7 
  4afb2a:	add    r10,0x8
  4afb2e:	cmp    rax,r10
  4afb31:	jne    4afb20 
  4afb33:	mov    r10d,ecx
  4afb36:	and    r10d,0x7
  4afb3a:	je     4afa70 
  4afb40:	cmp    BYTE PTR [r9+rax*1],0x0
  4afb45:	js     4afbb7 
  4afb47:	cmp    r10d,0x1
  4afb4b:	je     4afa70 
  4afb51:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4afb57:	js     4afbb7 
  4afb59:	cmp    r10d,0x2
  4afb5d:	je     4afa70 
  4afb63:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4afb69:	js     4afbb7 
  4afb6b:	cmp    r10d,0x3
  4afb6f:	je     4afa70 
  4afb75:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4afb7b:	js     4afbb7 
  4afb7d:	cmp    r10d,0x4
  4afb81:	je     4afa70 
  4afb87:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4afb8d:	js     4afbb7 
  4afb8f:	cmp    r10d,0x5
  4afb93:	je     4afa70 
  4afb99:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4afb9f:	js     4afbb7 
  4afba1:	cmp    r10d,0x6
  4afba5:	je     4afa70 
  4afbab:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4afbb1:	jns    4afa70 
  4afbb7:	test   rdx,rdx
  4afbba:	je     4afbcb 
  4afbbc:	cmp    rdx,rcx
  4afbbf:	je     4afbcb 
  4afbc1:	cmp    BYTE PTR [r9],0xc0
  4afbc5:	jl     4b06d6 
  4afbcb:	and    ecx,0x3f
  4afbce:	mov    r10,r9
  4afbd1:	jmp    4afc01 
  4afbd3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afbe0:	test   rax,rax
  4afbe3:	mov    r11,r14
  4afbe6:	je     4afbfe 
  4afbe8:	cmp    rcx,rax
  4afbeb:	jbe    4afbf8 
  4afbed:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4afbf1:	jge    4afbfe 
  4afbf3:	jmp    4b06c3 
  4afbf8:	jne    4b06c3 
  4afbfe:	sub    rcx,rax
  4afc01:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4afc0d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4afc15:	inc    r11
  4afc18:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4afc1d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4afc22:	cmp    r12,0x5
  4afc26:	mov    eax,0x4
  4afc2b:	cmovae rax,r12
  4afc2f:	cmp    r12,0x3
  4afc33:	jbe    4afa31 
  4afc39:	jmp    4afd30 
  4afc3e:	mov    r10,rdi
  4afc41:	jmp    4afc01 
  4afc43:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afc50:	mov    edx,0x4
  4afc55:	xor    eax,eax
  4afc57:	lea    rcx,[rax*8+0x4]
  4afc5f:	inc    rax
  4afc62:	neg    rdx
  4afc65:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afc70:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4afc76:	je     4afca0 
  4afc78:	add    rcx,0x8
  4afc7c:	lea    rdi,[rdx+rax*1]
  4afc80:	inc    rdi
  4afc83:	inc    rax
  4afc86:	cmp    rdi,0x1
  4afc8a:	jne    4afc70 
  4afc8c:	jmp    4afd30 
  4afc91:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afca0:	cmp    rbp,r13
  4afca3:	je     4b042e 
  4afca9:	mov    r9,r11
  4afcac:	mov    rdi,rbp
  4afcaf:	nop
  4afcb0:	mov    rdx,QWORD PTR [rdi+0x8]
  4afcb4:	lea    r8,[rdx-0x1]
  4afcb8:	cmp    r8,0xffe
  4afcbf:	jbe    4afce0 
  4afcc1:	add    rdi,0x10
  4afcc5:	inc    r9
  4afcc8:	cmp    rdi,r13
  4afccb:	jne    4afcb0 
  4afccd:	jmp    4b042e 
  4afcd2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4afce0:	mov    r8,QWORD PTR [rdi]
  4afce3:	lea    r11,[r9+0x1]
  4afce7:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4afcf2:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4afcfa:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4afcff:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4afd04:	cmp    rax,0x5
  4afd08:	mov    edx,0x4
  4afd0d:	cmovae rdx,rax
  4afd11:	lea    rbp,[rdi+0x10]
  4afd15:	cmp    rax,0x3
  4afd19:	jbe    4afc57 
  4afd1f:	inc    r9
  4afd22:	add    rdi,0x10
  4afd26:	mov    r11,r9
  4afd29:	mov    rbp,rdi
  4afd2c:	nop    DWORD PTR [rax+0x0]
  4afd30:	mov    r14,QWORD PTR [rsp+0x18]
  4afd35:	mov    rdx,QWORD PTR [rsp+0x20]
  4afd3a:	mov    r12,QWORD PTR [rsp+0x28]
  4afd3f:	mov    r8,QWORD PTR [rsp+0x30]
  4afd44:	mov    r9,QWORD PTR [rsp+0x38]
  4afd49:	mov    rdi,QWORD PTR [rsp+0x40]
  4afd4e:	mov    rax,QWORD PTR [rsp+0x48]
  4afd53:	mov    QWORD PTR [rsp+0x98],rax
  4afd5b:	cmp    rdx,r8
  4afd5e:	mov    rsi,r8
  4afd61:	cmovb  rsi,rdx
  4afd65:	mov    rcx,QWORD PTR [rsp+0x50]
  4afd6a:	cmp    rsi,rdi
  4afd6d:	mov    QWORD PTR [rsp+0x10],rdi
  4afd72:	cmovae rsi,rdi
  4afd76:	cmp    rsi,rcx
  4afd79:	cmovae rsi,rcx
  4afd7d:	test   rsi,rsi
  4afd80:	mov    QWORD PTR [rsp+0x60],r9
  4afd85:	je     4b0260 
  4afd8b:	mov    QWORD PTR [rsp+0x8],r8
  4afd90:	mov    QWORD PTR [rsp+0x148],rbp
  4afd98:	mov    QWORD PTR [rsp+0x150],r11
  4afda0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4afda8:	mov    rdi,QWORD PTR [rsp+0x100]
  4afdb0:	mov    r8,QWORD PTR [rsp+0x108]
  4afdb8:	mov    r11,rdi
  4afdbb:	shl    r11,0x4
  4afdbf:	mov    rax,QWORD PTR [rsp+0xa0]
  4afdc7:	add    r11,rax
  4afdca:	mov    QWORD PTR [rsp+0x1a8],r11
  4afdd2:	mov    r11,r8
  4afdd5:	shl    r11,0x4
  4afdd9:	add    r11,rax
  4afddc:	mov    QWORD PTR [rsp+0x1a0],r11
  4afde4:	mov    r11,QWORD PTR [rsp+0x110]
  4afdec:	mov    r13,r11
  4afdef:	shl    r13,0x4
  4afdf3:	add    r13,rax
  4afdf6:	mov    QWORD PTR [rsp+0x188],r13
  4afdfe:	mov    r13,QWORD PTR [rsp+0x118]
  4afe06:	mov    rbp,r13
  4afe09:	shl    rbp,0x4
  4afe0d:	add    rbp,rax
  4afe10:	mov    QWORD PTR [rsp+0x170],rbp
  4afe18:	mov    QWORD PTR [rsp+0x58],rdi
  4afe1d:	lea    rdi,[rdi+rdi*2]
  4afe21:	shl    rdi,0x6
  4afe25:	mov    rax,QWORD PTR [rsp+0x138]
  4afe2d:	add    rdi,rax
  4afe30:	mov    QWORD PTR [rsp+0x190],rdi
  4afe38:	mov    QWORD PTR [rsp+0x1b0],r8
  4afe40:	lea    rdi,[r8+r8*2]
  4afe44:	shl    rdi,0x6
  4afe48:	add    rdi,rax
  4afe4b:	mov    QWORD PTR [rsp+0x178],rdi
  4afe53:	mov    QWORD PTR [rsp+0x198],r11
  4afe5b:	lea    rdi,[r11+r11*2]
  4afe5f:	shl    rdi,0x6
  4afe63:	add    rdi,rax
  4afe66:	mov    QWORD PTR [rsp+0x168],rdi
  4afe6e:	mov    QWORD PTR [rsp+0x180],r13
  4afe76:	lea    rdi,[r13*2+0x0]
  4afe7e:	add    rdi,r13
  4afe81:	shl    rdi,0x6
  4afe85:	add    rdi,rax
  4afe88:	mov    QWORD PTR [rsp+0x160],rdi
  4afe90:	mov    QWORD PTR [rsp+0x140],rsi
  4afe98:	neg    rsi
  4afe9b:	mov    QWORD PTR [rsp+0x1b8],rsi
  4afea3:	neg    ecx
  4afea5:	movzx  eax,cx
  4afea8:	mov    QWORD PTR [rsp+0x158],rax
  4afeb0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4afeb8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4afebf:	mov    r8d,DWORD PTR [rsp+0xf8]
  4afec7:	mov    rsi,QWORD PTR [r15+0x208]
  4afece:	mov    rcx,rdx
  4afed1:	mov    edx,DWORD PTR [r15+0x218]
  4afed8:	mov    edi,0x1
  4afedd:	mov    QWORD PTR [rsp+0x78],r9
  4afee2:	mov    QWORD PTR [rsp+0x80],r12
  4afeea:	mov    QWORD PTR [rsp+0x1c0],r14
  4afef2:	mov    QWORD PTR [rsp+0x88],r14
  4afefa:	mov    QWORD PTR [rsp+0x90],rcx
  4aff02:	mov    QWORD PTR [rsp+0xb0],rcx
  4aff0a:	mov    rax,QWORD PTR [rsp+0xa8]
  4aff12:	mov    r13,r9
  4aff15:	mov    QWORD PTR [rsp+0x68],r12
  4aff1a:	jmp    4aff44 
  4aff1c:	nop    DWORD PTR [rax+0x0]
  4aff20:	test   r9b,r9b
  4aff23:	jne    4b02ff 
  4aff29:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4aff31:	add    rcx,rdi
  4aff34:	inc    rcx
  4aff37:	inc    rdi
  4aff3a:	cmp    rcx,0x1
  4aff3e:	je     4b02b0 
  4aff44:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4aff4c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4aff51:	movzx  ecx,WORD PTR [r15+rcx*2]
  4aff56:	mov    r9d,r10d
  4aff59:	add    rcx,rsi
  4aff5c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4aff60:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4aff66:	movzx  ecx,WORD PTR [r15+rcx*2]
  4aff6b:	mov    r9d,r11d
  4aff6e:	add    rcx,rsi
  4aff71:	mov    r11d,DWORD PTR [rcx+r9*4]
  4aff75:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4aff7b:	movzx  ecx,WORD PTR [r15+rcx*2]
  4aff80:	mov    r9d,ebp
  4aff83:	add    rcx,rsi
  4aff86:	mov    ebp,DWORD PTR [rcx+r9*4]
  4aff8a:	mov    rcx,QWORD PTR [rsp+0x98]
  4aff92:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4aff97:	movzx  ecx,WORD PTR [r15+rcx*2]
  4aff9c:	mov    r8d,r8d
  4aff9f:	add    rcx,rsi
  4affa2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4affa6:	cmp    r8d,edx
  4affa9:	jae    4affc0 
  4affab:	cmp    ebp,edx
  4affad:	jae    4affc0 
  4affaf:	cmp    r10d,edx
  4affb2:	jae    4affc0 
  4affb4:	cmp    r11d,edx
  4affb7:	jb     4aff29 
  4affbd:	nop    DWORD PTR [rax]
  4affc0:	cmp    r10d,edx
  4affc3:	jae    4affe0 
  4affc5:	xor    r9d,r9d
  4affc8:	cmp    r11d,DWORD PTR [r15+0x218]
  4affcf:	jae    4b007f 
  4affd5:	jmp    4b00f5 
  4affda:	nop    WORD PTR [rax+rax*1+0x0]
  4affe0:	mov    r14,QWORD PTR [rsp+0x58]
  4affe5:	cmp    r14,rbx
  4affe8:	jae    4b069e 
  4affee:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4afff6:	mov    r9,QWORD PTR [rcx+0x8]
  4afffa:	mov    rcx,QWORD PTR [rax+r14*8]
  4afffe:	lea    r12,[rcx+0x1]
  4b0002:	mov    QWORD PTR [rax+r14*8],r12
  4b0006:	cmp    rcx,0x18
  4b000a:	jae    4b0684 
  4b0010:	sub    r9d,DWORD PTR [rsp+0xb0]
  4b0018:	add    r9d,edi
  4b001b:	mov    r14,QWORD PTR [rsp+0x190]
  4b0023:	mov    DWORD PTR [r14+rcx*8],r10d
  4b0027:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4b002d:	cmp    r12,0x18
  4b0031:	jne    4b006e 
  4b0033:	mov    r9b,0x1
  4b0036:	mov    ecx,0x1
  4b003b:	mov    QWORD PTR [rsp+0x88],rcx
  4b0043:	mov    QWORD PTR [rsp+0x90],0x0
  4b004f:	mov    QWORD PTR [rsp+0xb0],0x0
  4b005b:	mov    r12,QWORD PTR [rsp+0x68]
  4b0060:	cmp    r11d,DWORD PTR [r15+0x218]
  4b0067:	jae    4b007f 
  4b0069:	jmp    4b00f5 
  4b006e:	xor    r9d,r9d
  4b0071:	mov    r12,QWORD PTR [rsp+0x68]
  4b0076:	cmp    r11d,DWORD PTR [r15+0x218]
  4b007d:	jb     4b00f5 
  4b007f:	mov    r14,QWORD PTR [rsp+0x1b0]
  4b0087:	cmp    r14,rbx
  4b008a:	jae    4b0699 
  4b0090:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4b0098:	mov    r13,QWORD PTR [rcx+0x8]
  4b009c:	mov    rcx,QWORD PTR [rax+r14*8]
  4b00a0:	lea    r12,[rcx+0x1]
  4b00a4:	mov    QWORD PTR [rax+r14*8],r12
  4b00a8:	cmp    rcx,0x17
  4b00ac:	ja     4b0684 
  4b00b2:	sub    r13d,DWORD PTR [rsp+0x8]
  4b00b7:	add    r13d,edi
  4b00ba:	mov    r14,QWORD PTR [rsp+0x178]
  4b00c2:	mov    DWORD PTR [r14+rcx*8],r11d
  4b00c6:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4b00cc:	cmp    r12,0x18
  4b00d0:	mov    r13,QWORD PTR [rsp+0x60]
  4b00d5:	mov    r12,QWORD PTR [rsp+0x68]
  4b00da:	jne    4b00f5 
  4b00dc:	mov    r9b,0x1
  4b00df:	mov    ecx,0x1
  4b00e4:	mov    QWORD PTR [rsp+0x80],rcx
  4b00ec:	mov    QWORD PTR [rsp+0x8],0x0
  4b00f5:	cmp    ebp,DWORD PTR [r15+0x218]
  4b00fc:	jb     4b0171 
  4b00fe:	mov    r14,QWORD PTR [rsp+0x198]
  4b0106:	cmp    r14,rbx
  4b0109:	jae    4b0699 
  4b010f:	mov    rcx,QWORD PTR [rsp+0x188]
  4b0117:	mov    r13,QWORD PTR [rcx+0x8]
  4b011b:	mov    rcx,QWORD PTR [rax+r14*8]
  4b011f:	lea    r12,[rcx+0x1]
  4b0123:	mov    QWORD PTR [rax+r14*8],r12
  4b0127:	cmp    rcx,0x17
  4b012b:	ja     4b0684 
  4b0131:	sub    r13d,DWORD PTR [rsp+0x10]
  4b0136:	add    r13d,edi
  4b0139:	mov    r14,QWORD PTR [rsp+0x168]
  4b0141:	mov    DWORD PTR [r14+rcx*8],ebp
  4b0145:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4b014b:	cmp    r12,0x18
  4b014f:	mov    r13,QWORD PTR [rsp+0x60]
  4b0154:	mov    r12,QWORD PTR [rsp+0x68]
  4b0159:	jne    4b0171 
  4b015b:	mov    r9b,0x1
  4b015e:	mov    ecx,0x1
  4b0163:	mov    QWORD PTR [rsp+0x78],rcx
  4b0168:	mov    QWORD PTR [rsp+0x10],0x0
  4b0171:	cmp    r8d,DWORD PTR [r15+0x218]
  4b0178:	jb     4aff20 
  4b017e:	mov    r14,QWORD PTR [rsp+0x180]
  4b0186:	cmp    r14,rbx
  4b0189:	jae    4b0699 
  4b018f:	mov    rcx,QWORD PTR [rsp+0x170]
  4b0197:	mov    r13,QWORD PTR [rcx+0x8]
  4b019b:	mov    rcx,QWORD PTR [rax+r14*8]
  4b019f:	lea    r12,[rcx+0x1]
  4b01a3:	mov    QWORD PTR [rax+r14*8],r12
  4b01a7:	cmp    rcx,0x17
  4b01ab:	ja     4b0684 
  4b01b1:	mov    rax,QWORD PTR [rsp+0x158]
  4b01b9:	add    eax,edi
  4b01bb:	add    r13d,eax
  4b01be:	mov    rax,QWORD PTR [rsp+0x160]
  4b01c6:	mov    DWORD PTR [rax+rcx*8],r8d
  4b01ca:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4b01d0:	cmp    r12,0x18
  4b01d4:	mov    rax,QWORD PTR [rsp+0xa8]
  4b01dc:	mov    r13,QWORD PTR [rsp+0x60]
  4b01e1:	mov    r12,QWORD PTR [rsp+0x68]
  4b01e6:	jne    4aff20 
  4b01ec:	mov    r14,QWORD PTR [rsp+0x88]
  4b01f4:	mov    QWORD PTR [rsp+0x18],r14
  4b01f9:	mov    rdx,QWORD PTR [rsp+0x90]
  4b0201:	mov    QWORD PTR [rsp+0x20],rdx
  4b0206:	mov    rax,QWORD PTR [rsp+0x8]
  4b020b:	mov    QWORD PTR [rsp+0x30],rax
  4b0210:	mov    r12,QWORD PTR [rsp+0x80]
  4b0218:	mov    QWORD PTR [rsp+0x28],r12
  4b021d:	mov    rcx,QWORD PTR [rsp+0x10]
  4b0222:	mov    QWORD PTR [rsp+0x40],rcx
  4b0227:	mov    rsi,QWORD PTR [rsp+0x78]
  4b022c:	mov    QWORD PTR [rsp+0x38],rsi
  4b0231:	mov    QWORD PTR [rsp+0x48],0x1
  4b023a:	mov    QWORD PTR [rsp+0x50],0x0
  4b0243:	mov    eax,0x1
  4b0248:	mov    QWORD PTR [rsp+0x98],rax
  4b0250:	jmp    4b0344 
  4b0255:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4b0260:	xor    edi,edi
  4b0262:	mov    rcx,QWORD PTR [rsp+0x10]
  4b0267:	mov    esi,DWORD PTR [rsp+0x74]
  4b026b:	test   rdx,rdx
  4b026e:	jne    4b0392 
  4b0274:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4b0280:	test   r8,r8
  4b0283:	jne    4b03b4 
  4b0289:	test   rcx,rcx
  4b028c:	jne    4b03d9 
  4b0292:	mov    rdx,QWORD PTR [rsp+0x50]
  4b0297:	test   rdx,rdx
  4b029a:	jne    4b0408 
  4b02a0:	jmp    4afa15 
  4b02a5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4b02b0:	mov    r14,QWORD PTR [rsp+0x88]
  4b02b8:	mov    QWORD PTR [rsp+0x18],r14
  4b02bd:	mov    rdx,QWORD PTR [rsp+0x90]
  4b02c5:	mov    QWORD PTR [rsp+0x20],rdx
  4b02ca:	mov    rax,QWORD PTR [rsp+0x8]
  4b02cf:	mov    QWORD PTR [rsp+0x30],rax
  4b02d4:	mov    r12,QWORD PTR [rsp+0x80]
  4b02dc:	mov    QWORD PTR [rsp+0x28],r12
  4b02e1:	mov    rcx,QWORD PTR [rsp+0x10]
  4b02e6:	mov    QWORD PTR [rsp+0x40],rcx
  4b02eb:	mov    rsi,QWORD PTR [rsp+0x78]
  4b02f0:	mov    QWORD PTR [rsp+0x38],rsi
  4b02f5:	mov    rdi,QWORD PTR [rsp+0x140]
  4b02fd:	jmp    4b0344 
  4b02ff:	mov    r14,QWORD PTR [rsp+0x88]
  4b0307:	mov    QWORD PTR [rsp+0x18],r14
  4b030c:	mov    rdx,QWORD PTR [rsp+0x90]
  4b0314:	mov    QWORD PTR [rsp+0x20],rdx
  4b0319:	mov    rax,QWORD PTR [rsp+0x8]
  4b031e:	mov    QWORD PTR [rsp+0x30],rax
  4b0323:	mov    r12,QWORD PTR [rsp+0x80]
  4b032b:	mov    QWORD PTR [rsp+0x28],r12
  4b0330:	mov    rcx,QWORD PTR [rsp+0x10]
  4b0335:	mov    QWORD PTR [rsp+0x40],rcx
  4b033a:	mov    rsi,QWORD PTR [rsp+0x78]
  4b033f:	mov    QWORD PTR [rsp+0x38],rsi
  4b0344:	mov    DWORD PTR [rsp+0xc8],r10d
  4b034c:	mov    DWORD PTR [rsp+0xd8],r11d
  4b0354:	mov    DWORD PTR [rsp+0xe8],ebp
  4b035b:	mov    DWORD PTR [rsp+0xf8],r8d
  4b0363:	mov    QWORD PTR [rsp+0x60],rsi
  4b0368:	mov    esi,DWORD PTR [rsp+0x74]
  4b036c:	mov    r13,QWORD PTR [rsp+0x130]
  4b0374:	mov    r11,QWORD PTR [rsp+0x150]
  4b037c:	mov    rbp,QWORD PTR [rsp+0x148]
  4b0384:	mov    r8,QWORD PTR [rsp+0x8]
  4b0389:	test   rdx,rdx
  4b038c:	je     4b0280 
  4b0392:	mov    rax,rdx
  4b0395:	sub    rax,rdi
  4b0398:	jb     4b064f 
  4b039e:	add    r14,rdi
  4b03a1:	mov    QWORD PTR [rsp+0x18],r14
  4b03a6:	mov    QWORD PTR [rsp+0x20],rax
  4b03ab:	test   r8,r8
  4b03ae:	je     4b0289 
  4b03b4:	mov    rax,r8
  4b03b7:	mov    rdx,r8
  4b03ba:	sub    rax,rdi
  4b03bd:	jb     4b064f 
  4b03c3:	add    r12,rdi
  4b03c6:	mov    QWORD PTR [rsp+0x28],r12
  4b03cb:	mov    QWORD PTR [rsp+0x30],rax
  4b03d0:	test   rcx,rcx
  4b03d3:	je     4b0292 
  4b03d9:	mov    rax,rcx
  4b03dc:	mov    rdx,rcx
  4b03df:	sub    rax,rdi
  4b03e2:	jb     4b064f 
  4b03e8:	mov    rcx,QWORD PTR [rsp+0x60]
  4b03ed:	add    rcx,rdi
  4b03f0:	mov    QWORD PTR [rsp+0x38],rcx
  4b03f5:	mov    QWORD PTR [rsp+0x40],rax
  4b03fa:	mov    rdx,QWORD PTR [rsp+0x50]
  4b03ff:	test   rdx,rdx
  4b0402:	je     4afa15 
  4b0408:	mov    rax,rdx
  4b040b:	sub    rax,rdi
  4b040e:	jb     4b064f 
  4b0414:	mov    r14,QWORD PTR [rsp+0x98]
  4b041c:	add    r14,rdi
  4b041f:	mov    QWORD PTR [rsp+0x48],r14
  4b0424:	mov    QWORD PTR [rsp+0x50],rax
  4b0429:	jmp    4afa15 
  4b042e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4b0436:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4b043e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4b0446:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4b044e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4b0456:	movups XMMWORD PTR [rsp+0x220],xmm2
  4b045e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4b0466:	movups XMMWORD PTR [rsp+0x200],xmm0
  4b046e:	mov    QWORD PTR [rsp+0x240],0x0
  4b047a:	xor    r12d,r12d
  4b047d:	jmp    4b048d 
  4b047f:	nop
  4b0480:	inc    r12
  4b0483:	cmp    r12,0x4
  4b0487:	je     4b063d 
  4b048d:	mov    rax,r12
  4b0490:	shl    rax,0x4
  4b0494:	lea    rdx,[rsp+0x200]
  4b049c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4b04a0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4b04a4:	mov    QWORD PTR [rsp+0xb8],r12
  4b04ac:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4b04b1:	cmp    r8,0x40
  4b04b5:	jb     4b0570 
  4b04bb:	mov    rsi,QWORD PTR [r15+0x2b0]
  4b04c2:	add    rsi,QWORD PTR [r15+0x270]
  4b04c9:	mov    rdi,r8
  4b04cc:	shr    rdi,0x2
  4b04d0:	cmp    rsi,rdi
  4b04d3:	ja     4b0579 
  4b04d9:	cmp    QWORD PTR [r15+0x298],0x0
  4b04e1:	jne    4b0579 
  4b04e7:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4b04ef:	mov    QWORD PTR [rsp+0x1c8],rdi
  4b04f7:	cmp    rdi,rbx
  4b04fa:	jae    4b06b3 
  4b0500:	shl    rdi,0x4
  4b0504:	mov    rax,QWORD PTR [rsp+0xa0]
  4b050c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4b0510:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4b0515:	mov    rcx,rdx
  4b0518:	sub    rcx,r8
  4b051b:	lea    rax,[rsp+0x120]
  4b0523:	mov    QWORD PTR [rsp+0x1d0],rax
  4b052b:	lea    rax,[rsp+0xb8]
  4b0533:	mov    QWORD PTR [rsp+0x1d8],rax
  4b053b:	lea    rax,[rsp+0x1c8]
  4b0543:	mov    QWORD PTR [rsp+0x1e0],rax
  4b054b:	mov    QWORD PTR [rsp+0x1e8],r15
  4b0553:	mov    rdi,r15
  4b0556:	lea    r8,[rsp+0x1d0]
  4b055e:	lea    r9,[rip+0x1e664b]        # 696bb0 
  4b0565:	call   60f2c0 
  4b056a:	jmp    4b0480 
  4b056f:	nop
  4b0570:	test   r8,r8
  4b0573:	je     4b0480 
  4b0579:	add    rax,rsp
  4b057c:	add    rax,0x18
  4b0580:	mov    rsi,QWORD PTR [rax]
  4b0583:	mov    r9d,0x1
  4b0589:	nop    DWORD PTR [rax+0x0]
  4b0590:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4b0596:	movzx  eax,WORD PTR [rcx+rax*2]
  4b059a:	add    rax,QWORD PTR [rcx+0x208]
  4b05a1:	mov    edx,edx
  4b05a3:	mov    edx,DWORD PTR [rax+rdx*4]
  4b05a6:	cmp    edx,DWORD PTR [r15+0x218]
  4b05ad:	jb     4b062c 
  4b05af:	mov    rax,QWORD PTR [rsp+0xb8]
  4b05b7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4b05bf:	cmp    rdi,rbx
  4b05c2:	jae    4b0674 
  4b05c8:	mov    r10,rdi
  4b05cb:	shl    r10,0x4
  4b05cf:	mov    r11,QWORD PTR [rsp+0xa0]
  4b05d7:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4b05dc:	shl    rax,0x4
  4b05e0:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4b05e5:	mov    r14,QWORD PTR [rsp+0x120]
  4b05ed:	mov    r11,QWORD PTR [rsp+0x128]
  4b05f5:	mov    rax,QWORD PTR [r14+rdi*8]
  4b05f9:	lea    r13,[rax+0x1]
  4b05fd:	mov    QWORD PTR [r14+rdi*8],r13
  4b0601:	cmp    rax,0x18
  4b0605:	jae    4b065f 
  4b0607:	sub    r10d,ebp
  4b060a:	add    r10d,r9d
  4b060d:	lea    rdi,[rdi+rdi*2]
  4b0611:	shl    rdi,0x6
  4b0615:	add    r11,rdi
  4b0618:	mov    DWORD PTR [r11+rax*8],edx
  4b061c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4b0622:	cmp    r13,0x18
  4b0626:	je     4b0480 
  4b062c:	cmp    r8,r9
  4b062f:	je     4b0480 
  4b0635:	inc    r9
  4b0638:	jmp    4b0590 
  4b063d:	add    rsp,0x248
  4b0644:	pop    rbx
  4b0645:	pop    r12
  4b0647:	pop    r13
  4b0649:	pop    r14
  4b064b:	pop    r15
  4b064d:	pop    rbp
  4b064e:	ret
  4b064f:	lea    rcx,[rip+0x1e6462]        # 696ab8 
  4b0656:	mov    rsi,rdx
  4b0659:	call   QWORD PTR [rip+0x1ef7a9]        # 69fe08 
  4b065f:	lea    rdx,[rip+0x1e8812]        # 698e78 
  4b0666:	mov    esi,0x18
  4b066b:	mov    rdi,rax
  4b066e:	call   QWORD PTR [rip+0x1ef75c]        # 69fdd0 
  4b0674:	lea    rdx,[rip+0x1e876d]        # 698de8 
  4b067b:	mov    rsi,rbx
  4b067e:	call   QWORD PTR [rip+0x1ef74c]        # 69fdd0 
  4b0684:	lea    rdx,[rip+0x1e87ed]        # 698e78 
  4b068b:	mov    esi,0x18
  4b0690:	mov    rdi,rcx
  4b0693:	call   QWORD PTR [rip+0x1ef737]        # 69fdd0 
  4b0699:	mov    QWORD PTR [rsp+0x58],r14
  4b069e:	lea    rdx,[rip+0x1e8743]        # 698de8 
  4b06a5:	mov    rdi,QWORD PTR [rsp+0x58]
  4b06aa:	mov    rsi,rbx
  4b06ad:	call   QWORD PTR [rip+0x1ef71d]        # 69fdd0 
  4b06b3:	lea    rdx,[rip+0x1e6416]        # 696ad0 
  4b06ba:	mov    rsi,rbx
  4b06bd:	call   QWORD PTR [rip+0x1ef70d]        # 69fdd0 
  4b06c3:	lea    r8,[rip+0x1eb8ce]        # 69bf98 
  4b06ca:	mov    rsi,rcx
  4b06cd:	mov    rdx,rax
  4b06d0:	call   QWORD PTR [rip+0x1ef892]        # 69ff68 
  4b06d6:	lea    r8,[rip+0x1eb8d3]        # 69bfb0 
  4b06dd:	mov    rsi,rcx
  4b06e0:	call   QWORD PTR [rip+0x1ef882]        # 69ff68 
