
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000004aeb30 :
  4aeb30:	push   rbp
  4aeb31:	push   r15
  4aeb33:	push   r14
  4aeb35:	push   r13
  4aeb37:	push   r12
  4aeb39:	push   rbx
  4aeb3a:	sub    rsp,0x248
  4aeb41:	mov    rbx,rcx
  4aeb44:	mov    rbp,rdx
  4aeb47:	mov    r15,rdi
  4aeb4a:	mov    QWORD PTR [rsp+0xa8],r8
  4aeb52:	mov    QWORD PTR [rsp+0x120],r8
  4aeb5a:	mov    QWORD PTR [rsp+0x138],r9
  4aeb62:	mov    QWORD PTR [rsp+0x128],r9
  4aeb6a:	mov    QWORD PTR [rsp+0xc0],rdi
  4aeb72:	mov    DWORD PTR [rsp+0xc8],0x0
  4aeb7d:	mov    QWORD PTR [rsp+0xd0],rdi
  4aeb85:	mov    DWORD PTR [rsp+0xd8],0x0
  4aeb90:	mov    QWORD PTR [rsp+0xe0],rdi
  4aeb98:	mov    DWORD PTR [rsp+0xe8],0x0
  4aeba3:	mov    QWORD PTR [rsp+0xf0],rdi
  4aebab:	mov    DWORD PTR [rsp+0xf8],0x0
  4aebb6:	pxor   xmm0,xmm0
  4aebba:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4aebc3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4aebcc:	mov    QWORD PTR [rsp+0x18],0x1
  4aebd5:	mov    QWORD PTR [rsp+0x20],0x0
  4aebde:	mov    QWORD PTR [rsp+0x28],0x1
  4aebe7:	mov    QWORD PTR [rsp+0x30],0x0
  4aebf0:	mov    QWORD PTR [rsp+0x38],0x1
  4aebf9:	mov    QWORD PTR [rsp+0x40],0x0
  4aec02:	mov    QWORD PTR [rsp+0x48],0x1
  4aec0b:	mov    QWORD PTR [rsp+0x50],0x0
  4aec14:	mov    r13,rcx
  4aec17:	shl    r13,0x4
  4aec1b:	add    r13,rdx
  4aec1e:	xor    r11d,r11d
  4aec21:	mov    QWORD PTR [rsp+0xa0],rdx
  4aec29:	mov    DWORD PTR [rsp+0x74],esi
  4aec2d:	mov    QWORD PTR [rsp+0x130],r13
  4aec35:	test   sil,0x1
  4aec39:	je     4aee70 
  4aec3f:	mov    eax,0x4
  4aec44:	xor    r12d,r12d
  4aec47:	movabs rsi,0x8080808080808080
  4aec51:	lea    r8,[r12*8+0x4]
  4aec59:	inc    r12
  4aec5c:	neg    rax
  4aec5f:	nop
  4aec60:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4aec66:	je     4aec93 
  4aec68:	add    r8,0x8
  4aec6c:	lea    rcx,[rax+r12*1]
  4aec70:	inc    rcx
  4aec73:	inc    r12
  4aec76:	cmp    rcx,0x1
  4aec7a:	jne    4aec60 
  4aec7c:	jmp    4aef50 
  4aec81:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aec90:	inc    r11
  4aec93:	cmp    rbp,r13
  4aec96:	je     4af64e 
  4aec9c:	mov    rax,rbp
  4aec9f:	add    rbp,0x10
  4aeca3:	mov    rcx,QWORD PTR [rax+0x8]
  4aeca7:	lea    rdx,[rcx-0x1]
  4aecab:	cmp    rdx,0xffe
  4aecb2:	ja     4aec90 
  4aecb4:	mov    rdi,QWORD PTR [rax]
  4aecb7:	cmp    BYTE PTR [rdi],0x0
  4aecba:	js     4aee5e 
  4aecc0:	mov    r14,r11
  4aecc3:	mov    edx,ecx
  4aecc5:	and    edx,0xfc0
  4aeccb:	lea    r9,[rdi+rdx*1]
  4aeccf:	test   rdx,rdx
  4aecd2:	je     4aed22 
  4aecd4:	xor    eax,eax
  4aecd6:	cs nop WORD PTR [rax+rax*1+0x0]
  4aece0:	lea    r10,[rdi+rax*1]
  4aece4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4aece9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4aecef:	por    xmm1,xmm0
  4aecf3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4aecf9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4aecff:	por    xmm2,xmm0
  4aed03:	por    xmm2,xmm1
  4aed07:	pmovmskb r11d,xmm2
  4aed0c:	test   r11d,r11d
  4aed0f:	jne    4aee00 
  4aed15:	add    rax,0x40
  4aed19:	add    r10,0x40
  4aed1d:	cmp    r10,r9
  4aed20:	jne    4aece0 
  4aed22:	mov    rax,rcx
  4aed25:	and    rax,0x38
  4aed29:	mov    r11,r14
  4aed2c:	je     4aed53 
  4aed2e:	xor    r10d,r10d
  4aed31:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aed40:	test   QWORD PTR [r9+r10*1],rsi
  4aed44:	jne    4aedd7 
  4aed4a:	add    r10,0x8
  4aed4e:	cmp    rax,r10
  4aed51:	jne    4aed40 
  4aed53:	mov    r10d,ecx
  4aed56:	and    r10d,0x7
  4aed5a:	je     4aec90 
  4aed60:	cmp    BYTE PTR [r9+rax*1],0x0
  4aed65:	js     4aedd7 
  4aed67:	cmp    r10d,0x1
  4aed6b:	je     4aec90 
  4aed71:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4aed77:	js     4aedd7 
  4aed79:	cmp    r10d,0x2
  4aed7d:	je     4aec90 
  4aed83:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4aed89:	js     4aedd7 
  4aed8b:	cmp    r10d,0x3
  4aed8f:	je     4aec90 
  4aed95:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4aed9b:	js     4aedd7 
  4aed9d:	cmp    r10d,0x4
  4aeda1:	je     4aec90 
  4aeda7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4aedad:	js     4aedd7 
  4aedaf:	cmp    r10d,0x5
  4aedb3:	je     4aec90 
  4aedb9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4aedbf:	js     4aedd7 
  4aedc1:	cmp    r10d,0x6
  4aedc5:	je     4aec90 
  4aedcb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4aedd1:	jns    4aec90 
  4aedd7:	test   rdx,rdx
  4aedda:	je     4aedeb 
  4aeddc:	cmp    rdx,rcx
  4aeddf:	je     4aedeb 
  4aede1:	cmp    BYTE PTR [r9],0xc0
  4aede5:	jl     4af8f6 
  4aedeb:	and    ecx,0x3f
  4aedee:	mov    r10,r9
  4aedf1:	jmp    4aee21 
  4aedf3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aee00:	test   rax,rax
  4aee03:	mov    r11,r14
  4aee06:	je     4aee1e 
  4aee08:	cmp    rcx,rax
  4aee0b:	jbe    4aee18 
  4aee0d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4aee11:	jge    4aee1e 
  4aee13:	jmp    4af8e3 
  4aee18:	jne    4af8e3 
  4aee1e:	sub    rcx,rax
  4aee21:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4aee2d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4aee35:	inc    r11
  4aee38:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4aee3d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4aee42:	cmp    r12,0x5
  4aee46:	mov    eax,0x4
  4aee4b:	cmovae rax,r12
  4aee4f:	cmp    r12,0x3
  4aee53:	jbe    4aec51 
  4aee59:	jmp    4aef50 
  4aee5e:	mov    r10,rdi
  4aee61:	jmp    4aee21 
  4aee63:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aee70:	mov    edx,0x4
  4aee75:	xor    eax,eax
  4aee77:	lea    rcx,[rax*8+0x4]
  4aee7f:	inc    rax
  4aee82:	neg    rdx
  4aee85:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aee90:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4aee96:	je     4aeec0 
  4aee98:	add    rcx,0x8
  4aee9c:	lea    rdi,[rdx+rax*1]
  4aeea0:	inc    rdi
  4aeea3:	inc    rax
  4aeea6:	cmp    rdi,0x1
  4aeeaa:	jne    4aee90 
  4aeeac:	jmp    4aef50 
  4aeeb1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aeec0:	cmp    rbp,r13
  4aeec3:	je     4af64e 
  4aeec9:	mov    r9,r11
  4aeecc:	mov    rdi,rbp
  4aeecf:	nop
  4aeed0:	mov    rdx,QWORD PTR [rdi+0x8]
  4aeed4:	lea    r8,[rdx-0x1]
  4aeed8:	cmp    r8,0xffe
  4aeedf:	jbe    4aef00 
  4aeee1:	add    rdi,0x10
  4aeee5:	inc    r9
  4aeee8:	cmp    rdi,r13
  4aeeeb:	jne    4aeed0 
  4aeeed:	jmp    4af64e 
  4aeef2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4aef00:	mov    r8,QWORD PTR [rdi]
  4aef03:	lea    r11,[r9+0x1]
  4aef07:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4aef12:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4aef1a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4aef1f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4aef24:	cmp    rax,0x5
  4aef28:	mov    edx,0x4
  4aef2d:	cmovae rdx,rax
  4aef31:	lea    rbp,[rdi+0x10]
  4aef35:	cmp    rax,0x3
  4aef39:	jbe    4aee77 
  4aef3f:	inc    r9
  4aef42:	add    rdi,0x10
  4aef46:	mov    r11,r9
  4aef49:	mov    rbp,rdi
  4aef4c:	nop    DWORD PTR [rax+0x0]
  4aef50:	mov    r14,QWORD PTR [rsp+0x18]
  4aef55:	mov    rdx,QWORD PTR [rsp+0x20]
  4aef5a:	mov    r12,QWORD PTR [rsp+0x28]
  4aef5f:	mov    r8,QWORD PTR [rsp+0x30]
  4aef64:	mov    r9,QWORD PTR [rsp+0x38]
  4aef69:	mov    rdi,QWORD PTR [rsp+0x40]
  4aef6e:	mov    rax,QWORD PTR [rsp+0x48]
  4aef73:	mov    QWORD PTR [rsp+0x98],rax
  4aef7b:	cmp    rdx,r8
  4aef7e:	mov    rsi,r8
  4aef81:	cmovb  rsi,rdx
  4aef85:	mov    rcx,QWORD PTR [rsp+0x50]
  4aef8a:	cmp    rsi,rdi
  4aef8d:	mov    QWORD PTR [rsp+0x10],rdi
  4aef92:	cmovae rsi,rdi
  4aef96:	cmp    rsi,rcx
  4aef99:	cmovae rsi,rcx
  4aef9d:	test   rsi,rsi
  4aefa0:	mov    QWORD PTR [rsp+0x60],r9
  4aefa5:	je     4af480 
  4aefab:	mov    QWORD PTR [rsp+0x8],r8
  4aefb0:	mov    QWORD PTR [rsp+0x148],rbp
  4aefb8:	mov    QWORD PTR [rsp+0x150],r11
  4aefc0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4aefc8:	mov    rdi,QWORD PTR [rsp+0x100]
  4aefd0:	mov    r8,QWORD PTR [rsp+0x108]
  4aefd8:	mov    r11,rdi
  4aefdb:	shl    r11,0x4
  4aefdf:	mov    rax,QWORD PTR [rsp+0xa0]
  4aefe7:	add    r11,rax
  4aefea:	mov    QWORD PTR [rsp+0x1a8],r11
  4aeff2:	mov    r11,r8
  4aeff5:	shl    r11,0x4
  4aeff9:	add    r11,rax
  4aeffc:	mov    QWORD PTR [rsp+0x1a0],r11
  4af004:	mov    r11,QWORD PTR [rsp+0x110]
  4af00c:	mov    r13,r11
  4af00f:	shl    r13,0x4
  4af013:	add    r13,rax
  4af016:	mov    QWORD PTR [rsp+0x188],r13
  4af01e:	mov    r13,QWORD PTR [rsp+0x118]
  4af026:	mov    rbp,r13
  4af029:	shl    rbp,0x4
  4af02d:	add    rbp,rax
  4af030:	mov    QWORD PTR [rsp+0x170],rbp
  4af038:	mov    QWORD PTR [rsp+0x58],rdi
  4af03d:	lea    rdi,[rdi+rdi*2]
  4af041:	shl    rdi,0x6
  4af045:	mov    rax,QWORD PTR [rsp+0x138]
  4af04d:	add    rdi,rax
  4af050:	mov    QWORD PTR [rsp+0x190],rdi
  4af058:	mov    QWORD PTR [rsp+0x1b0],r8
  4af060:	lea    rdi,[r8+r8*2]
  4af064:	shl    rdi,0x6
  4af068:	add    rdi,rax
  4af06b:	mov    QWORD PTR [rsp+0x178],rdi
  4af073:	mov    QWORD PTR [rsp+0x198],r11
  4af07b:	lea    rdi,[r11+r11*2]
  4af07f:	shl    rdi,0x6
  4af083:	add    rdi,rax
  4af086:	mov    QWORD PTR [rsp+0x168],rdi
  4af08e:	mov    QWORD PTR [rsp+0x180],r13
  4af096:	lea    rdi,[r13*2+0x0]
  4af09e:	add    rdi,r13
  4af0a1:	shl    rdi,0x6
  4af0a5:	add    rdi,rax
  4af0a8:	mov    QWORD PTR [rsp+0x160],rdi
  4af0b0:	mov    QWORD PTR [rsp+0x140],rsi
  4af0b8:	neg    rsi
  4af0bb:	mov    QWORD PTR [rsp+0x1b8],rsi
  4af0c3:	neg    ecx
  4af0c5:	movzx  eax,cx
  4af0c8:	mov    QWORD PTR [rsp+0x158],rax
  4af0d0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4af0d8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4af0df:	mov    r8d,DWORD PTR [rsp+0xf8]
  4af0e7:	mov    rsi,QWORD PTR [r15+0x208]
  4af0ee:	mov    rcx,rdx
  4af0f1:	mov    edx,DWORD PTR [r15+0x218]
  4af0f8:	mov    edi,0x1
  4af0fd:	mov    QWORD PTR [rsp+0x78],r9
  4af102:	mov    QWORD PTR [rsp+0x80],r12
  4af10a:	mov    QWORD PTR [rsp+0x1c0],r14
  4af112:	mov    QWORD PTR [rsp+0x88],r14
  4af11a:	mov    QWORD PTR [rsp+0x90],rcx
  4af122:	mov    QWORD PTR [rsp+0xb0],rcx
  4af12a:	mov    rax,QWORD PTR [rsp+0xa8]
  4af132:	mov    r13,r9
  4af135:	mov    QWORD PTR [rsp+0x68],r12
  4af13a:	jmp    4af164 
  4af13c:	nop    DWORD PTR [rax+0x0]
  4af140:	test   r9b,r9b
  4af143:	jne    4af51f 
  4af149:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4af151:	add    rcx,rdi
  4af154:	inc    rcx
  4af157:	inc    rdi
  4af15a:	cmp    rcx,0x1
  4af15e:	je     4af4d0 
  4af164:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4af16c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4af171:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af176:	mov    r9d,r10d
  4af179:	add    rcx,rsi
  4af17c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4af180:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4af186:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af18b:	mov    r9d,r11d
  4af18e:	add    rcx,rsi
  4af191:	mov    r11d,DWORD PTR [rcx+r9*4]
  4af195:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4af19b:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af1a0:	mov    r9d,ebp
  4af1a3:	add    rcx,rsi
  4af1a6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4af1aa:	mov    rcx,QWORD PTR [rsp+0x98]
  4af1b2:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4af1b7:	movzx  ecx,WORD PTR [r15+rcx*2]
  4af1bc:	mov    r8d,r8d
  4af1bf:	add    rcx,rsi
  4af1c2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4af1c6:	cmp    r8d,edx
  4af1c9:	jae    4af1e0 
  4af1cb:	cmp    ebp,edx
  4af1cd:	jae    4af1e0 
  4af1cf:	cmp    r10d,edx
  4af1d2:	jae    4af1e0 
  4af1d4:	cmp    r11d,edx
  4af1d7:	jb     4af149 
  4af1dd:	nop    DWORD PTR [rax]
  4af1e0:	cmp    r10d,edx
  4af1e3:	jae    4af200 
  4af1e5:	xor    r9d,r9d
  4af1e8:	cmp    r11d,DWORD PTR [r15+0x218]
  4af1ef:	jae    4af29f 
  4af1f5:	jmp    4af315 
  4af1fa:	nop    WORD PTR [rax+rax*1+0x0]
  4af200:	mov    r14,QWORD PTR [rsp+0x58]
  4af205:	cmp    r14,rbx
  4af208:	jae    4af8be 
  4af20e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4af216:	mov    r9,QWORD PTR [rcx+0x8]
  4af21a:	mov    rcx,QWORD PTR [rax+r14*8]
  4af21e:	lea    r12,[rcx+0x1]
  4af222:	mov    QWORD PTR [rax+r14*8],r12
  4af226:	cmp    rcx,0x18
  4af22a:	jae    4af8a4 
  4af230:	sub    r9d,DWORD PTR [rsp+0xb0]
  4af238:	add    r9d,edi
  4af23b:	mov    r14,QWORD PTR [rsp+0x190]
  4af243:	mov    DWORD PTR [r14+rcx*8],r10d
  4af247:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4af24d:	cmp    r12,0x18
  4af251:	jne    4af28e 
  4af253:	mov    r9b,0x1
  4af256:	mov    ecx,0x1
  4af25b:	mov    QWORD PTR [rsp+0x88],rcx
  4af263:	mov    QWORD PTR [rsp+0x90],0x0
  4af26f:	mov    QWORD PTR [rsp+0xb0],0x0
  4af27b:	mov    r12,QWORD PTR [rsp+0x68]
  4af280:	cmp    r11d,DWORD PTR [r15+0x218]
  4af287:	jae    4af29f 
  4af289:	jmp    4af315 
  4af28e:	xor    r9d,r9d
  4af291:	mov    r12,QWORD PTR [rsp+0x68]
  4af296:	cmp    r11d,DWORD PTR [r15+0x218]
  4af29d:	jb     4af315 
  4af29f:	mov    r14,QWORD PTR [rsp+0x1b0]
  4af2a7:	cmp    r14,rbx
  4af2aa:	jae    4af8b9 
  4af2b0:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4af2b8:	mov    r13,QWORD PTR [rcx+0x8]
  4af2bc:	mov    rcx,QWORD PTR [rax+r14*8]
  4af2c0:	lea    r12,[rcx+0x1]
  4af2c4:	mov    QWORD PTR [rax+r14*8],r12
  4af2c8:	cmp    rcx,0x17
  4af2cc:	ja     4af8a4 
  4af2d2:	sub    r13d,DWORD PTR [rsp+0x8]
  4af2d7:	add    r13d,edi
  4af2da:	mov    r14,QWORD PTR [rsp+0x178]
  4af2e2:	mov    DWORD PTR [r14+rcx*8],r11d
  4af2e6:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4af2ec:	cmp    r12,0x18
  4af2f0:	mov    r13,QWORD PTR [rsp+0x60]
  4af2f5:	mov    r12,QWORD PTR [rsp+0x68]
  4af2fa:	jne    4af315 
  4af2fc:	mov    r9b,0x1
  4af2ff:	mov    ecx,0x1
  4af304:	mov    QWORD PTR [rsp+0x80],rcx
  4af30c:	mov    QWORD PTR [rsp+0x8],0x0
  4af315:	cmp    ebp,DWORD PTR [r15+0x218]
  4af31c:	jb     4af391 
  4af31e:	mov    r14,QWORD PTR [rsp+0x198]
  4af326:	cmp    r14,rbx
  4af329:	jae    4af8b9 
  4af32f:	mov    rcx,QWORD PTR [rsp+0x188]
  4af337:	mov    r13,QWORD PTR [rcx+0x8]
  4af33b:	mov    rcx,QWORD PTR [rax+r14*8]
  4af33f:	lea    r12,[rcx+0x1]
  4af343:	mov    QWORD PTR [rax+r14*8],r12
  4af347:	cmp    rcx,0x17
  4af34b:	ja     4af8a4 
  4af351:	sub    r13d,DWORD PTR [rsp+0x10]
  4af356:	add    r13d,edi
  4af359:	mov    r14,QWORD PTR [rsp+0x168]
  4af361:	mov    DWORD PTR [r14+rcx*8],ebp
  4af365:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4af36b:	cmp    r12,0x18
  4af36f:	mov    r13,QWORD PTR [rsp+0x60]
  4af374:	mov    r12,QWORD PTR [rsp+0x68]
  4af379:	jne    4af391 
  4af37b:	mov    r9b,0x1
  4af37e:	mov    ecx,0x1
  4af383:	mov    QWORD PTR [rsp+0x78],rcx
  4af388:	mov    QWORD PTR [rsp+0x10],0x0
  4af391:	cmp    r8d,DWORD PTR [r15+0x218]
  4af398:	jb     4af140 
  4af39e:	mov    r14,QWORD PTR [rsp+0x180]
  4af3a6:	cmp    r14,rbx
  4af3a9:	jae    4af8b9 
  4af3af:	mov    rcx,QWORD PTR [rsp+0x170]
  4af3b7:	mov    r13,QWORD PTR [rcx+0x8]
  4af3bb:	mov    rcx,QWORD PTR [rax+r14*8]
  4af3bf:	lea    r12,[rcx+0x1]
  4af3c3:	mov    QWORD PTR [rax+r14*8],r12
  4af3c7:	cmp    rcx,0x17
  4af3cb:	ja     4af8a4 
  4af3d1:	mov    rax,QWORD PTR [rsp+0x158]
  4af3d9:	add    eax,edi
  4af3db:	add    r13d,eax
  4af3de:	mov    rax,QWORD PTR [rsp+0x160]
  4af3e6:	mov    DWORD PTR [rax+rcx*8],r8d
  4af3ea:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4af3f0:	cmp    r12,0x18
  4af3f4:	mov    rax,QWORD PTR [rsp+0xa8]
  4af3fc:	mov    r13,QWORD PTR [rsp+0x60]
  4af401:	mov    r12,QWORD PTR [rsp+0x68]
  4af406:	jne    4af140 
  4af40c:	mov    r14,QWORD PTR [rsp+0x88]
  4af414:	mov    QWORD PTR [rsp+0x18],r14
  4af419:	mov    rdx,QWORD PTR [rsp+0x90]
  4af421:	mov    QWORD PTR [rsp+0x20],rdx
  4af426:	mov    rax,QWORD PTR [rsp+0x8]
  4af42b:	mov    QWORD PTR [rsp+0x30],rax
  4af430:	mov    r12,QWORD PTR [rsp+0x80]
  4af438:	mov    QWORD PTR [rsp+0x28],r12
  4af43d:	mov    rcx,QWORD PTR [rsp+0x10]
  4af442:	mov    QWORD PTR [rsp+0x40],rcx
  4af447:	mov    rsi,QWORD PTR [rsp+0x78]
  4af44c:	mov    QWORD PTR [rsp+0x38],rsi
  4af451:	mov    QWORD PTR [rsp+0x48],0x1
  4af45a:	mov    QWORD PTR [rsp+0x50],0x0
  4af463:	mov    eax,0x1
  4af468:	mov    QWORD PTR [rsp+0x98],rax
  4af470:	jmp    4af564 
  4af475:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af480:	xor    edi,edi
  4af482:	mov    rcx,QWORD PTR [rsp+0x10]
  4af487:	mov    esi,DWORD PTR [rsp+0x74]
  4af48b:	test   rdx,rdx
  4af48e:	jne    4af5b2 
  4af494:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af4a0:	test   r8,r8
  4af4a3:	jne    4af5d4 
  4af4a9:	test   rcx,rcx
  4af4ac:	jne    4af5f9 
  4af4b2:	mov    rdx,QWORD PTR [rsp+0x50]
  4af4b7:	test   rdx,rdx
  4af4ba:	jne    4af628 
  4af4c0:	jmp    4aec35 
  4af4c5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4af4d0:	mov    r14,QWORD PTR [rsp+0x88]
  4af4d8:	mov    QWORD PTR [rsp+0x18],r14
  4af4dd:	mov    rdx,QWORD PTR [rsp+0x90]
  4af4e5:	mov    QWORD PTR [rsp+0x20],rdx
  4af4ea:	mov    rax,QWORD PTR [rsp+0x8]
  4af4ef:	mov    QWORD PTR [rsp+0x30],rax
  4af4f4:	mov    r12,QWORD PTR [rsp+0x80]
  4af4fc:	mov    QWORD PTR [rsp+0x28],r12
  4af501:	mov    rcx,QWORD PTR [rsp+0x10]
  4af506:	mov    QWORD PTR [rsp+0x40],rcx
  4af50b:	mov    rsi,QWORD PTR [rsp+0x78]
  4af510:	mov    QWORD PTR [rsp+0x38],rsi
  4af515:	mov    rdi,QWORD PTR [rsp+0x140]
  4af51d:	jmp    4af564 
  4af51f:	mov    r14,QWORD PTR [rsp+0x88]
  4af527:	mov    QWORD PTR [rsp+0x18],r14
  4af52c:	mov    rdx,QWORD PTR [rsp+0x90]
  4af534:	mov    QWORD PTR [rsp+0x20],rdx
  4af539:	mov    rax,QWORD PTR [rsp+0x8]
  4af53e:	mov    QWORD PTR [rsp+0x30],rax
  4af543:	mov    r12,QWORD PTR [rsp+0x80]
  4af54b:	mov    QWORD PTR [rsp+0x28],r12
  4af550:	mov    rcx,QWORD PTR [rsp+0x10]
  4af555:	mov    QWORD PTR [rsp+0x40],rcx
  4af55a:	mov    rsi,QWORD PTR [rsp+0x78]
  4af55f:	mov    QWORD PTR [rsp+0x38],rsi
  4af564:	mov    DWORD PTR [rsp+0xc8],r10d
  4af56c:	mov    DWORD PTR [rsp+0xd8],r11d
  4af574:	mov    DWORD PTR [rsp+0xe8],ebp
  4af57b:	mov    DWORD PTR [rsp+0xf8],r8d
  4af583:	mov    QWORD PTR [rsp+0x60],rsi
  4af588:	mov    esi,DWORD PTR [rsp+0x74]
  4af58c:	mov    r13,QWORD PTR [rsp+0x130]
  4af594:	mov    r11,QWORD PTR [rsp+0x150]
  4af59c:	mov    rbp,QWORD PTR [rsp+0x148]
  4af5a4:	mov    r8,QWORD PTR [rsp+0x8]
  4af5a9:	test   rdx,rdx
  4af5ac:	je     4af4a0 
  4af5b2:	mov    rax,rdx
  4af5b5:	sub    rax,rdi
  4af5b8:	jb     4af86f 
  4af5be:	add    r14,rdi
  4af5c1:	mov    QWORD PTR [rsp+0x18],r14
  4af5c6:	mov    QWORD PTR [rsp+0x20],rax
  4af5cb:	test   r8,r8
  4af5ce:	je     4af4a9 
  4af5d4:	mov    rax,r8
  4af5d7:	mov    rdx,r8
  4af5da:	sub    rax,rdi
  4af5dd:	jb     4af86f 
  4af5e3:	add    r12,rdi
  4af5e6:	mov    QWORD PTR [rsp+0x28],r12
  4af5eb:	mov    QWORD PTR [rsp+0x30],rax
  4af5f0:	test   rcx,rcx
  4af5f3:	je     4af4b2 
  4af5f9:	mov    rax,rcx
  4af5fc:	mov    rdx,rcx
  4af5ff:	sub    rax,rdi
  4af602:	jb     4af86f 
  4af608:	mov    rcx,QWORD PTR [rsp+0x60]
  4af60d:	add    rcx,rdi
  4af610:	mov    QWORD PTR [rsp+0x38],rcx
  4af615:	mov    QWORD PTR [rsp+0x40],rax
  4af61a:	mov    rdx,QWORD PTR [rsp+0x50]
  4af61f:	test   rdx,rdx
  4af622:	je     4aec35 
  4af628:	mov    rax,rdx
  4af62b:	sub    rax,rdi
  4af62e:	jb     4af86f 
  4af634:	mov    r14,QWORD PTR [rsp+0x98]
  4af63c:	add    r14,rdi
  4af63f:	mov    QWORD PTR [rsp+0x48],r14
  4af644:	mov    QWORD PTR [rsp+0x50],rax
  4af649:	jmp    4aec35 
  4af64e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4af656:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4af65e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4af666:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4af66e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4af676:	movups XMMWORD PTR [rsp+0x220],xmm2
  4af67e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4af686:	movups XMMWORD PTR [rsp+0x200],xmm0
  4af68e:	mov    QWORD PTR [rsp+0x240],0x0
  4af69a:	xor    r12d,r12d
  4af69d:	jmp    4af6ad 
  4af69f:	nop
  4af6a0:	inc    r12
  4af6a3:	cmp    r12,0x4
  4af6a7:	je     4af85d 
  4af6ad:	mov    rax,r12
  4af6b0:	shl    rax,0x4
  4af6b4:	lea    rdx,[rsp+0x200]
  4af6bc:	mov    rcx,QWORD PTR [rdx+rax*1]
  4af6c0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4af6c4:	mov    QWORD PTR [rsp+0xb8],r12
  4af6cc:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4af6d1:	cmp    r8,0x40
  4af6d5:	jb     4af790 
  4af6db:	mov    rsi,QWORD PTR [r15+0x2b0]
  4af6e2:	add    rsi,QWORD PTR [r15+0x270]
  4af6e9:	mov    rdi,r8
  4af6ec:	shr    rdi,0x2
  4af6f0:	cmp    rsi,rdi
  4af6f3:	ja     4af799 
  4af6f9:	cmp    QWORD PTR [r15+0x298],0x0
  4af701:	jne    4af799 
  4af707:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4af70f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4af717:	cmp    rdi,rbx
  4af71a:	jae    4af8d3 
  4af720:	shl    rdi,0x4
  4af724:	mov    rax,QWORD PTR [rsp+0xa0]
  4af72c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4af730:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4af735:	mov    rcx,rdx
  4af738:	sub    rcx,r8
  4af73b:	lea    rax,[rsp+0x120]
  4af743:	mov    QWORD PTR [rsp+0x1d0],rax
  4af74b:	lea    rax,[rsp+0xb8]
  4af753:	mov    QWORD PTR [rsp+0x1d8],rax
  4af75b:	lea    rax,[rsp+0x1c8]
  4af763:	mov    QWORD PTR [rsp+0x1e0],rax
  4af76b:	mov    QWORD PTR [rsp+0x1e8],r15
  4af773:	mov    rdi,r15
  4af776:	lea    r8,[rsp+0x1d0]
  4af77e:	lea    r9,[rip+0x1e7403]        # 696b88 
  4af785:	call   60f2c0 
  4af78a:	jmp    4af6a0 
  4af78f:	nop
  4af790:	test   r8,r8
  4af793:	je     4af6a0 
  4af799:	add    rax,rsp
  4af79c:	add    rax,0x18
  4af7a0:	mov    rsi,QWORD PTR [rax]
  4af7a3:	mov    r9d,0x1
  4af7a9:	nop    DWORD PTR [rax+0x0]
  4af7b0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4af7b6:	movzx  eax,WORD PTR [rcx+rax*2]
  4af7ba:	add    rax,QWORD PTR [rcx+0x208]
  4af7c1:	mov    edx,edx
  4af7c3:	mov    edx,DWORD PTR [rax+rdx*4]
  4af7c6:	cmp    edx,DWORD PTR [r15+0x218]
  4af7cd:	jb     4af84c 
  4af7cf:	mov    rax,QWORD PTR [rsp+0xb8]
  4af7d7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4af7df:	cmp    rdi,rbx
  4af7e2:	jae    4af894 
  4af7e8:	mov    r10,rdi
  4af7eb:	shl    r10,0x4
  4af7ef:	mov    r11,QWORD PTR [rsp+0xa0]
  4af7f7:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4af7fc:	shl    rax,0x4
  4af800:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4af805:	mov    r14,QWORD PTR [rsp+0x120]
  4af80d:	mov    r11,QWORD PTR [rsp+0x128]
  4af815:	mov    rax,QWORD PTR [r14+rdi*8]
  4af819:	lea    r13,[rax+0x1]
  4af81d:	mov    QWORD PTR [r14+rdi*8],r13
  4af821:	cmp    rax,0x18
  4af825:	jae    4af87f 
  4af827:	sub    r10d,ebp
  4af82a:	add    r10d,r9d
  4af82d:	lea    rdi,[rdi+rdi*2]
  4af831:	shl    rdi,0x6
  4af835:	add    r11,rdi
  4af838:	mov    DWORD PTR [r11+rax*8],edx
  4af83c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4af842:	cmp    r13,0x18
  4af846:	je     4af6a0 
  4af84c:	cmp    r8,r9
  4af84f:	je     4af6a0 
  4af855:	inc    r9
  4af858:	jmp    4af7b0 
  4af85d:	add    rsp,0x248
  4af864:	pop    rbx
  4af865:	pop    r12
  4af867:	pop    r13
  4af869:	pop    r14
  4af86b:	pop    r15
  4af86d:	pop    rbp
  4af86e:	ret
  4af86f:	lea    rcx,[rip+0x1e7242]        # 696ab8 
  4af876:	mov    rsi,rdx
  4af879:	call   QWORD PTR [rip+0x1f0589]        # 69fe08 
  4af87f:	lea    rdx,[rip+0x1e95f2]        # 698e78 
  4af886:	mov    esi,0x18
  4af88b:	mov    rdi,rax
  4af88e:	call   QWORD PTR [rip+0x1f053c]        # 69fdd0 
  4af894:	lea    rdx,[rip+0x1e954d]        # 698de8 
  4af89b:	mov    rsi,rbx
  4af89e:	call   QWORD PTR [rip+0x1f052c]        # 69fdd0 
  4af8a4:	lea    rdx,[rip+0x1e95cd]        # 698e78 
  4af8ab:	mov    esi,0x18
  4af8b0:	mov    rdi,rcx
  4af8b3:	call   QWORD PTR [rip+0x1f0517]        # 69fdd0 
  4af8b9:	mov    QWORD PTR [rsp+0x58],r14
  4af8be:	lea    rdx,[rip+0x1e9523]        # 698de8 
  4af8c5:	mov    rdi,QWORD PTR [rsp+0x58]
  4af8ca:	mov    rsi,rbx
  4af8cd:	call   QWORD PTR [rip+0x1f04fd]        # 69fdd0 
  4af8d3:	lea    rdx,[rip+0x1e71f6]        # 696ad0 
  4af8da:	mov    rsi,rbx
  4af8dd:	call   QWORD PTR [rip+0x1f04ed]        # 69fdd0 
  4af8e3:	lea    r8,[rip+0x1ec6ae]        # 69bf98 
  4af8ea:	mov    rsi,rcx
  4af8ed:	mov    rdx,rax
  4af8f0:	call   QWORD PTR [rip+0x1f0672]        # 69ff68 
  4af8f6:	lea    r8,[rip+0x1ec6b3]        # 69bfb0 
  4af8fd:	mov    rsi,rcx
  4af900:	call   QWORD PTR [rip+0x1f0662]        # 69ff68 
