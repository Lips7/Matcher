
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

00000000004abba0 :
  4abba0:	push   rbp
  4abba1:	push   r15
  4abba3:	push   r14
  4abba5:	push   r13
  4abba7:	push   r12
  4abba9:	push   rbx
  4abbaa:	sub    rsp,0x248
  4abbb1:	mov    rbx,rcx
  4abbb4:	mov    rbp,rdx
  4abbb7:	mov    r15,rdi
  4abbba:	mov    QWORD PTR [rsp+0xa8],r8
  4abbc2:	mov    QWORD PTR [rsp+0x120],r8
  4abbca:	mov    QWORD PTR [rsp+0x138],r9
  4abbd2:	mov    QWORD PTR [rsp+0x128],r9
  4abbda:	mov    QWORD PTR [rsp+0xc0],rdi
  4abbe2:	mov    DWORD PTR [rsp+0xc8],0x0
  4abbed:	mov    QWORD PTR [rsp+0xd0],rdi
  4abbf5:	mov    DWORD PTR [rsp+0xd8],0x0
  4abc00:	mov    QWORD PTR [rsp+0xe0],rdi
  4abc08:	mov    DWORD PTR [rsp+0xe8],0x0
  4abc13:	mov    QWORD PTR [rsp+0xf0],rdi
  4abc1b:	mov    DWORD PTR [rsp+0xf8],0x0
  4abc26:	pxor   xmm0,xmm0
  4abc2a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4abc33:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4abc3c:	mov    QWORD PTR [rsp+0x18],0x1
  4abc45:	mov    QWORD PTR [rsp+0x20],0x0
  4abc4e:	mov    QWORD PTR [rsp+0x28],0x1
  4abc57:	mov    QWORD PTR [rsp+0x30],0x0
  4abc60:	mov    QWORD PTR [rsp+0x38],0x1
  4abc69:	mov    QWORD PTR [rsp+0x40],0x0
  4abc72:	mov    QWORD PTR [rsp+0x48],0x1
  4abc7b:	mov    QWORD PTR [rsp+0x50],0x0
  4abc84:	mov    r13,rcx
  4abc87:	shl    r13,0x4
  4abc8b:	add    r13,rdx
  4abc8e:	xor    r11d,r11d
  4abc91:	mov    QWORD PTR [rsp+0xa0],rdx
  4abc99:	mov    DWORD PTR [rsp+0x74],esi
  4abc9d:	mov    QWORD PTR [rsp+0x130],r13
  4abca5:	test   sil,0x1
  4abca9:	je     4abee0 
  4abcaf:	mov    eax,0x4
  4abcb4:	xor    r12d,r12d
  4abcb7:	movabs rsi,0x8080808080808080
  4abcc1:	lea    r8,[r12*8+0x4]
  4abcc9:	inc    r12
  4abccc:	neg    rax
  4abccf:	nop
  4abcd0:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4abcd6:	je     4abd03 
  4abcd8:	add    r8,0x8
  4abcdc:	lea    rcx,[rax+r12*1]
  4abce0:	inc    rcx
  4abce3:	inc    r12
  4abce6:	cmp    rcx,0x1
  4abcea:	jne    4abcd0 
  4abcec:	jmp    4abfc0 
  4abcf1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abd00:	inc    r11
  4abd03:	cmp    rbp,r13
  4abd06:	je     4ac6be 
  4abd0c:	mov    rax,rbp
  4abd0f:	add    rbp,0x10
  4abd13:	mov    rcx,QWORD PTR [rax+0x8]
  4abd17:	lea    rdx,[rcx-0x1]
  4abd1b:	cmp    rdx,0xffe
  4abd22:	ja     4abd00 
  4abd24:	mov    rdi,QWORD PTR [rax]
  4abd27:	cmp    BYTE PTR [rdi],0x0
  4abd2a:	js     4abece 
  4abd30:	mov    r14,r11
  4abd33:	mov    edx,ecx
  4abd35:	and    edx,0xfc0
  4abd3b:	lea    r9,[rdi+rdx*1]
  4abd3f:	test   rdx,rdx
  4abd42:	je     4abd92 
  4abd44:	xor    eax,eax
  4abd46:	cs nop WORD PTR [rax+rax*1+0x0]
  4abd50:	lea    r10,[rdi+rax*1]
  4abd54:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4abd59:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4abd5f:	por    xmm1,xmm0
  4abd63:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4abd69:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4abd6f:	por    xmm2,xmm0
  4abd73:	por    xmm2,xmm1
  4abd77:	pmovmskb r11d,xmm2
  4abd7c:	test   r11d,r11d
  4abd7f:	jne    4abe70 
  4abd85:	add    rax,0x40
  4abd89:	add    r10,0x40
  4abd8d:	cmp    r10,r9
  4abd90:	jne    4abd50 
  4abd92:	mov    rax,rcx
  4abd95:	and    rax,0x38
  4abd99:	mov    r11,r14
  4abd9c:	je     4abdc3 
  4abd9e:	xor    r10d,r10d
  4abda1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abdb0:	test   QWORD PTR [r9+r10*1],rsi
  4abdb4:	jne    4abe47 
  4abdba:	add    r10,0x8
  4abdbe:	cmp    rax,r10
  4abdc1:	jne    4abdb0 
  4abdc3:	mov    r10d,ecx
  4abdc6:	and    r10d,0x7
  4abdca:	je     4abd00 
  4abdd0:	cmp    BYTE PTR [r9+rax*1],0x0
  4abdd5:	js     4abe47 
  4abdd7:	cmp    r10d,0x1
  4abddb:	je     4abd00 
  4abde1:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4abde7:	js     4abe47 
  4abde9:	cmp    r10d,0x2
  4abded:	je     4abd00 
  4abdf3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4abdf9:	js     4abe47 
  4abdfb:	cmp    r10d,0x3
  4abdff:	je     4abd00 
  4abe05:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4abe0b:	js     4abe47 
  4abe0d:	cmp    r10d,0x4
  4abe11:	je     4abd00 
  4abe17:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4abe1d:	js     4abe47 
  4abe1f:	cmp    r10d,0x5
  4abe23:	je     4abd00 
  4abe29:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4abe2f:	js     4abe47 
  4abe31:	cmp    r10d,0x6
  4abe35:	je     4abd00 
  4abe3b:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4abe41:	jns    4abd00 
  4abe47:	test   rdx,rdx
  4abe4a:	je     4abe5b 
  4abe4c:	cmp    rdx,rcx
  4abe4f:	je     4abe5b 
  4abe51:	cmp    BYTE PTR [r9],0xc0
  4abe55:	jl     4ac966 
  4abe5b:	and    ecx,0x3f
  4abe5e:	mov    r10,r9
  4abe61:	jmp    4abe91 
  4abe63:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abe70:	test   rax,rax
  4abe73:	mov    r11,r14
  4abe76:	je     4abe8e 
  4abe78:	cmp    rcx,rax
  4abe7b:	jbe    4abe88 
  4abe7d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4abe81:	jge    4abe8e 
  4abe83:	jmp    4ac953 
  4abe88:	jne    4ac953 
  4abe8e:	sub    rcx,rax
  4abe91:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4abe9d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4abea5:	inc    r11
  4abea8:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4abead:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4abeb2:	cmp    r12,0x5
  4abeb6:	mov    eax,0x4
  4abebb:	cmovae rax,r12
  4abebf:	cmp    r12,0x3
  4abec3:	jbe    4abcc1 
  4abec9:	jmp    4abfc0 
  4abece:	mov    r10,rdi
  4abed1:	jmp    4abe91 
  4abed3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abee0:	mov    edx,0x4
  4abee5:	xor    eax,eax
  4abee7:	lea    rcx,[rax*8+0x4]
  4abeef:	inc    rax
  4abef2:	neg    rdx
  4abef5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abf00:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4abf06:	je     4abf30 
  4abf08:	add    rcx,0x8
  4abf0c:	lea    rdi,[rdx+rax*1]
  4abf10:	inc    rdi
  4abf13:	inc    rax
  4abf16:	cmp    rdi,0x1
  4abf1a:	jne    4abf00 
  4abf1c:	jmp    4abfc0 
  4abf21:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abf30:	cmp    rbp,r13
  4abf33:	je     4ac6be 
  4abf39:	mov    r9,r11
  4abf3c:	mov    rdi,rbp
  4abf3f:	nop
  4abf40:	mov    rdx,QWORD PTR [rdi+0x8]
  4abf44:	lea    r8,[rdx-0x1]
  4abf48:	cmp    r8,0xffe
  4abf4f:	jbe    4abf70 
  4abf51:	add    rdi,0x10
  4abf55:	inc    r9
  4abf58:	cmp    rdi,r13
  4abf5b:	jne    4abf40 
  4abf5d:	jmp    4ac6be 
  4abf62:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4abf70:	mov    r8,QWORD PTR [rdi]
  4abf73:	lea    r11,[r9+0x1]
  4abf77:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4abf82:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4abf8a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4abf8f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4abf94:	cmp    rax,0x5
  4abf98:	mov    edx,0x4
  4abf9d:	cmovae rdx,rax
  4abfa1:	lea    rbp,[rdi+0x10]
  4abfa5:	cmp    rax,0x3
  4abfa9:	jbe    4abee7 
  4abfaf:	inc    r9
  4abfb2:	add    rdi,0x10
  4abfb6:	mov    r11,r9
  4abfb9:	mov    rbp,rdi
  4abfbc:	nop    DWORD PTR [rax+0x0]
  4abfc0:	mov    r14,QWORD PTR [rsp+0x18]
  4abfc5:	mov    rdx,QWORD PTR [rsp+0x20]
  4abfca:	mov    r12,QWORD PTR [rsp+0x28]
  4abfcf:	mov    r8,QWORD PTR [rsp+0x30]
  4abfd4:	mov    r9,QWORD PTR [rsp+0x38]
  4abfd9:	mov    rdi,QWORD PTR [rsp+0x40]
  4abfde:	mov    rax,QWORD PTR [rsp+0x48]
  4abfe3:	mov    QWORD PTR [rsp+0x98],rax
  4abfeb:	cmp    rdx,r8
  4abfee:	mov    rsi,r8
  4abff1:	cmovb  rsi,rdx
  4abff5:	mov    rcx,QWORD PTR [rsp+0x50]
  4abffa:	cmp    rsi,rdi
  4abffd:	mov    QWORD PTR [rsp+0x10],rdi
  4ac002:	cmovae rsi,rdi
  4ac006:	cmp    rsi,rcx
  4ac009:	cmovae rsi,rcx
  4ac00d:	test   rsi,rsi
  4ac010:	mov    QWORD PTR [rsp+0x60],r9
  4ac015:	je     4ac4f0 
  4ac01b:	mov    QWORD PTR [rsp+0x8],r8
  4ac020:	mov    QWORD PTR [rsp+0x148],rbp
  4ac028:	mov    QWORD PTR [rsp+0x150],r11
  4ac030:	mov    r10d,DWORD PTR [rsp+0xc8]
  4ac038:	mov    rdi,QWORD PTR [rsp+0x100]
  4ac040:	mov    r8,QWORD PTR [rsp+0x108]
  4ac048:	mov    r11,rdi
  4ac04b:	shl    r11,0x4
  4ac04f:	mov    rax,QWORD PTR [rsp+0xa0]
  4ac057:	add    r11,rax
  4ac05a:	mov    QWORD PTR [rsp+0x1a8],r11
  4ac062:	mov    r11,r8
  4ac065:	shl    r11,0x4
  4ac069:	add    r11,rax
  4ac06c:	mov    QWORD PTR [rsp+0x1a0],r11
  4ac074:	mov    r11,QWORD PTR [rsp+0x110]
  4ac07c:	mov    r13,r11
  4ac07f:	shl    r13,0x4
  4ac083:	add    r13,rax
  4ac086:	mov    QWORD PTR [rsp+0x188],r13
  4ac08e:	mov    r13,QWORD PTR [rsp+0x118]
  4ac096:	mov    rbp,r13
  4ac099:	shl    rbp,0x4
  4ac09d:	add    rbp,rax
  4ac0a0:	mov    QWORD PTR [rsp+0x170],rbp
  4ac0a8:	mov    QWORD PTR [rsp+0x58],rdi
  4ac0ad:	lea    rdi,[rdi+rdi*2]
  4ac0b1:	shl    rdi,0x6
  4ac0b5:	mov    rax,QWORD PTR [rsp+0x138]
  4ac0bd:	add    rdi,rax
  4ac0c0:	mov    QWORD PTR [rsp+0x190],rdi
  4ac0c8:	mov    QWORD PTR [rsp+0x1b0],r8
  4ac0d0:	lea    rdi,[r8+r8*2]
  4ac0d4:	shl    rdi,0x6
  4ac0d8:	add    rdi,rax
  4ac0db:	mov    QWORD PTR [rsp+0x178],rdi
  4ac0e3:	mov    QWORD PTR [rsp+0x198],r11
  4ac0eb:	lea    rdi,[r11+r11*2]
  4ac0ef:	shl    rdi,0x6
  4ac0f3:	add    rdi,rax
  4ac0f6:	mov    QWORD PTR [rsp+0x168],rdi
  4ac0fe:	mov    QWORD PTR [rsp+0x180],r13
  4ac106:	lea    rdi,[r13*2+0x0]
  4ac10e:	add    rdi,r13
  4ac111:	shl    rdi,0x6
  4ac115:	add    rdi,rax
  4ac118:	mov    QWORD PTR [rsp+0x160],rdi
  4ac120:	mov    QWORD PTR [rsp+0x140],rsi
  4ac128:	neg    rsi
  4ac12b:	mov    QWORD PTR [rsp+0x1b8],rsi
  4ac133:	neg    ecx
  4ac135:	movzx  eax,cx
  4ac138:	mov    QWORD PTR [rsp+0x158],rax
  4ac140:	mov    r11d,DWORD PTR [rsp+0xd8]
  4ac148:	mov    ebp,DWORD PTR [rsp+0xe8]
  4ac14f:	mov    r8d,DWORD PTR [rsp+0xf8]
  4ac157:	mov    rsi,QWORD PTR [r15+0x208]
  4ac15e:	mov    rcx,rdx
  4ac161:	mov    edx,DWORD PTR [r15+0x218]
  4ac168:	mov    edi,0x1
  4ac16d:	mov    QWORD PTR [rsp+0x78],r9
  4ac172:	mov    QWORD PTR [rsp+0x80],r12
  4ac17a:	mov    QWORD PTR [rsp+0x1c0],r14
  4ac182:	mov    QWORD PTR [rsp+0x88],r14
  4ac18a:	mov    QWORD PTR [rsp+0x90],rcx
  4ac192:	mov    QWORD PTR [rsp+0xb0],rcx
  4ac19a:	mov    rax,QWORD PTR [rsp+0xa8]
  4ac1a2:	mov    r13,r9
  4ac1a5:	mov    QWORD PTR [rsp+0x68],r12
  4ac1aa:	jmp    4ac1d4 
  4ac1ac:	nop    DWORD PTR [rax+0x0]
  4ac1b0:	test   r9b,r9b
  4ac1b3:	jne    4ac58f 
  4ac1b9:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4ac1c1:	add    rcx,rdi
  4ac1c4:	inc    rcx
  4ac1c7:	inc    rdi
  4ac1ca:	cmp    rcx,0x1
  4ac1ce:	je     4ac540 
  4ac1d4:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4ac1dc:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ac1e1:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ac1e6:	mov    r9d,r10d
  4ac1e9:	add    rcx,rsi
  4ac1ec:	mov    r10d,DWORD PTR [rcx+r9*4]
  4ac1f0:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4ac1f6:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ac1fb:	mov    r9d,r11d
  4ac1fe:	add    rcx,rsi
  4ac201:	mov    r11d,DWORD PTR [rcx+r9*4]
  4ac205:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4ac20b:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ac210:	mov    r9d,ebp
  4ac213:	add    rcx,rsi
  4ac216:	mov    ebp,DWORD PTR [rcx+r9*4]
  4ac21a:	mov    rcx,QWORD PTR [rsp+0x98]
  4ac222:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ac227:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ac22c:	mov    r8d,r8d
  4ac22f:	add    rcx,rsi
  4ac232:	mov    r8d,DWORD PTR [rcx+r8*4]
  4ac236:	cmp    r8d,edx
  4ac239:	jae    4ac250 
  4ac23b:	cmp    ebp,edx
  4ac23d:	jae    4ac250 
  4ac23f:	cmp    r10d,edx
  4ac242:	jae    4ac250 
  4ac244:	cmp    r11d,edx
  4ac247:	jb     4ac1b9 
  4ac24d:	nop    DWORD PTR [rax]
  4ac250:	cmp    r10d,edx
  4ac253:	jae    4ac270 
  4ac255:	xor    r9d,r9d
  4ac258:	cmp    r11d,DWORD PTR [r15+0x218]
  4ac25f:	jae    4ac30f 
  4ac265:	jmp    4ac385 
  4ac26a:	nop    WORD PTR [rax+rax*1+0x0]
  4ac270:	mov    r14,QWORD PTR [rsp+0x58]
  4ac275:	cmp    r14,rbx
  4ac278:	jae    4ac92e 
  4ac27e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4ac286:	mov    r9,QWORD PTR [rcx+0x8]
  4ac28a:	mov    rcx,QWORD PTR [rax+r14*8]
  4ac28e:	lea    r12,[rcx+0x1]
  4ac292:	mov    QWORD PTR [rax+r14*8],r12
  4ac296:	cmp    rcx,0x18
  4ac29a:	jae    4ac914 
  4ac2a0:	sub    r9d,DWORD PTR [rsp+0xb0]
  4ac2a8:	add    r9d,edi
  4ac2ab:	mov    r14,QWORD PTR [rsp+0x190]
  4ac2b3:	mov    DWORD PTR [r14+rcx*8],r10d
  4ac2b7:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4ac2bd:	cmp    r12,0x18
  4ac2c1:	jne    4ac2fe 
  4ac2c3:	mov    r9b,0x1
  4ac2c6:	mov    ecx,0x1
  4ac2cb:	mov    QWORD PTR [rsp+0x88],rcx
  4ac2d3:	mov    QWORD PTR [rsp+0x90],0x0
  4ac2df:	mov    QWORD PTR [rsp+0xb0],0x0
  4ac2eb:	mov    r12,QWORD PTR [rsp+0x68]
  4ac2f0:	cmp    r11d,DWORD PTR [r15+0x218]
  4ac2f7:	jae    4ac30f 
  4ac2f9:	jmp    4ac385 
  4ac2fe:	xor    r9d,r9d
  4ac301:	mov    r12,QWORD PTR [rsp+0x68]
  4ac306:	cmp    r11d,DWORD PTR [r15+0x218]
  4ac30d:	jb     4ac385 
  4ac30f:	mov    r14,QWORD PTR [rsp+0x1b0]
  4ac317:	cmp    r14,rbx
  4ac31a:	jae    4ac929 
  4ac320:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4ac328:	mov    r13,QWORD PTR [rcx+0x8]
  4ac32c:	mov    rcx,QWORD PTR [rax+r14*8]
  4ac330:	lea    r12,[rcx+0x1]
  4ac334:	mov    QWORD PTR [rax+r14*8],r12
  4ac338:	cmp    rcx,0x17
  4ac33c:	ja     4ac914 
  4ac342:	sub    r13d,DWORD PTR [rsp+0x8]
  4ac347:	add    r13d,edi
  4ac34a:	mov    r14,QWORD PTR [rsp+0x178]
  4ac352:	mov    DWORD PTR [r14+rcx*8],r11d
  4ac356:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ac35c:	cmp    r12,0x18
  4ac360:	mov    r13,QWORD PTR [rsp+0x60]
  4ac365:	mov    r12,QWORD PTR [rsp+0x68]
  4ac36a:	jne    4ac385 
  4ac36c:	mov    r9b,0x1
  4ac36f:	mov    ecx,0x1
  4ac374:	mov    QWORD PTR [rsp+0x80],rcx
  4ac37c:	mov    QWORD PTR [rsp+0x8],0x0
  4ac385:	cmp    ebp,DWORD PTR [r15+0x218]
  4ac38c:	jb     4ac401 
  4ac38e:	mov    r14,QWORD PTR [rsp+0x198]
  4ac396:	cmp    r14,rbx
  4ac399:	jae    4ac929 
  4ac39f:	mov    rcx,QWORD PTR [rsp+0x188]
  4ac3a7:	mov    r13,QWORD PTR [rcx+0x8]
  4ac3ab:	mov    rcx,QWORD PTR [rax+r14*8]
  4ac3af:	lea    r12,[rcx+0x1]
  4ac3b3:	mov    QWORD PTR [rax+r14*8],r12
  4ac3b7:	cmp    rcx,0x17
  4ac3bb:	ja     4ac914 
  4ac3c1:	sub    r13d,DWORD PTR [rsp+0x10]
  4ac3c6:	add    r13d,edi
  4ac3c9:	mov    r14,QWORD PTR [rsp+0x168]
  4ac3d1:	mov    DWORD PTR [r14+rcx*8],ebp
  4ac3d5:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ac3db:	cmp    r12,0x18
  4ac3df:	mov    r13,QWORD PTR [rsp+0x60]
  4ac3e4:	mov    r12,QWORD PTR [rsp+0x68]
  4ac3e9:	jne    4ac401 
  4ac3eb:	mov    r9b,0x1
  4ac3ee:	mov    ecx,0x1
  4ac3f3:	mov    QWORD PTR [rsp+0x78],rcx
  4ac3f8:	mov    QWORD PTR [rsp+0x10],0x0
  4ac401:	cmp    r8d,DWORD PTR [r15+0x218]
  4ac408:	jb     4ac1b0 
  4ac40e:	mov    r14,QWORD PTR [rsp+0x180]
  4ac416:	cmp    r14,rbx
  4ac419:	jae    4ac929 
  4ac41f:	mov    rcx,QWORD PTR [rsp+0x170]
  4ac427:	mov    r13,QWORD PTR [rcx+0x8]
  4ac42b:	mov    rcx,QWORD PTR [rax+r14*8]
  4ac42f:	lea    r12,[rcx+0x1]
  4ac433:	mov    QWORD PTR [rax+r14*8],r12
  4ac437:	cmp    rcx,0x17
  4ac43b:	ja     4ac914 
  4ac441:	mov    rax,QWORD PTR [rsp+0x158]
  4ac449:	add    eax,edi
  4ac44b:	add    r13d,eax
  4ac44e:	mov    rax,QWORD PTR [rsp+0x160]
  4ac456:	mov    DWORD PTR [rax+rcx*8],r8d
  4ac45a:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4ac460:	cmp    r12,0x18
  4ac464:	mov    rax,QWORD PTR [rsp+0xa8]
  4ac46c:	mov    r13,QWORD PTR [rsp+0x60]
  4ac471:	mov    r12,QWORD PTR [rsp+0x68]
  4ac476:	jne    4ac1b0 
  4ac47c:	mov    r14,QWORD PTR [rsp+0x88]
  4ac484:	mov    QWORD PTR [rsp+0x18],r14
  4ac489:	mov    rdx,QWORD PTR [rsp+0x90]
  4ac491:	mov    QWORD PTR [rsp+0x20],rdx
  4ac496:	mov    rax,QWORD PTR [rsp+0x8]
  4ac49b:	mov    QWORD PTR [rsp+0x30],rax
  4ac4a0:	mov    r12,QWORD PTR [rsp+0x80]
  4ac4a8:	mov    QWORD PTR [rsp+0x28],r12
  4ac4ad:	mov    rcx,QWORD PTR [rsp+0x10]
  4ac4b2:	mov    QWORD PTR [rsp+0x40],rcx
  4ac4b7:	mov    rsi,QWORD PTR [rsp+0x78]
  4ac4bc:	mov    QWORD PTR [rsp+0x38],rsi
  4ac4c1:	mov    QWORD PTR [rsp+0x48],0x1
  4ac4ca:	mov    QWORD PTR [rsp+0x50],0x0
  4ac4d3:	mov    eax,0x1
  4ac4d8:	mov    QWORD PTR [rsp+0x98],rax
  4ac4e0:	jmp    4ac5d4 
  4ac4e5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ac4f0:	xor    edi,edi
  4ac4f2:	mov    rcx,QWORD PTR [rsp+0x10]
  4ac4f7:	mov    esi,DWORD PTR [rsp+0x74]
  4ac4fb:	test   rdx,rdx
  4ac4fe:	jne    4ac622 
  4ac504:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ac510:	test   r8,r8
  4ac513:	jne    4ac644 
  4ac519:	test   rcx,rcx
  4ac51c:	jne    4ac669 
  4ac522:	mov    rdx,QWORD PTR [rsp+0x50]
  4ac527:	test   rdx,rdx
  4ac52a:	jne    4ac698 
  4ac530:	jmp    4abca5 
  4ac535:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ac540:	mov    r14,QWORD PTR [rsp+0x88]
  4ac548:	mov    QWORD PTR [rsp+0x18],r14
  4ac54d:	mov    rdx,QWORD PTR [rsp+0x90]
  4ac555:	mov    QWORD PTR [rsp+0x20],rdx
  4ac55a:	mov    rax,QWORD PTR [rsp+0x8]
  4ac55f:	mov    QWORD PTR [rsp+0x30],rax
  4ac564:	mov    r12,QWORD PTR [rsp+0x80]
  4ac56c:	mov    QWORD PTR [rsp+0x28],r12
  4ac571:	mov    rcx,QWORD PTR [rsp+0x10]
  4ac576:	mov    QWORD PTR [rsp+0x40],rcx
  4ac57b:	mov    rsi,QWORD PTR [rsp+0x78]
  4ac580:	mov    QWORD PTR [rsp+0x38],rsi
  4ac585:	mov    rdi,QWORD PTR [rsp+0x140]
  4ac58d:	jmp    4ac5d4 
  4ac58f:	mov    r14,QWORD PTR [rsp+0x88]
  4ac597:	mov    QWORD PTR [rsp+0x18],r14
  4ac59c:	mov    rdx,QWORD PTR [rsp+0x90]
  4ac5a4:	mov    QWORD PTR [rsp+0x20],rdx
  4ac5a9:	mov    rax,QWORD PTR [rsp+0x8]
  4ac5ae:	mov    QWORD PTR [rsp+0x30],rax
  4ac5b3:	mov    r12,QWORD PTR [rsp+0x80]
  4ac5bb:	mov    QWORD PTR [rsp+0x28],r12
  4ac5c0:	mov    rcx,QWORD PTR [rsp+0x10]
  4ac5c5:	mov    QWORD PTR [rsp+0x40],rcx
  4ac5ca:	mov    rsi,QWORD PTR [rsp+0x78]
  4ac5cf:	mov    QWORD PTR [rsp+0x38],rsi
  4ac5d4:	mov    DWORD PTR [rsp+0xc8],r10d
  4ac5dc:	mov    DWORD PTR [rsp+0xd8],r11d
  4ac5e4:	mov    DWORD PTR [rsp+0xe8],ebp
  4ac5eb:	mov    DWORD PTR [rsp+0xf8],r8d
  4ac5f3:	mov    QWORD PTR [rsp+0x60],rsi
  4ac5f8:	mov    esi,DWORD PTR [rsp+0x74]
  4ac5fc:	mov    r13,QWORD PTR [rsp+0x130]
  4ac604:	mov    r11,QWORD PTR [rsp+0x150]
  4ac60c:	mov    rbp,QWORD PTR [rsp+0x148]
  4ac614:	mov    r8,QWORD PTR [rsp+0x8]
  4ac619:	test   rdx,rdx
  4ac61c:	je     4ac510 
  4ac622:	mov    rax,rdx
  4ac625:	sub    rax,rdi
  4ac628:	jb     4ac8df 
  4ac62e:	add    r14,rdi
  4ac631:	mov    QWORD PTR [rsp+0x18],r14
  4ac636:	mov    QWORD PTR [rsp+0x20],rax
  4ac63b:	test   r8,r8
  4ac63e:	je     4ac519 
  4ac644:	mov    rax,r8
  4ac647:	mov    rdx,r8
  4ac64a:	sub    rax,rdi
  4ac64d:	jb     4ac8df 
  4ac653:	add    r12,rdi
  4ac656:	mov    QWORD PTR [rsp+0x28],r12
  4ac65b:	mov    QWORD PTR [rsp+0x30],rax
  4ac660:	test   rcx,rcx
  4ac663:	je     4ac522 
  4ac669:	mov    rax,rcx
  4ac66c:	mov    rdx,rcx
  4ac66f:	sub    rax,rdi
  4ac672:	jb     4ac8df 
  4ac678:	mov    rcx,QWORD PTR [rsp+0x60]
  4ac67d:	add    rcx,rdi
  4ac680:	mov    QWORD PTR [rsp+0x38],rcx
  4ac685:	mov    QWORD PTR [rsp+0x40],rax
  4ac68a:	mov    rdx,QWORD PTR [rsp+0x50]
  4ac68f:	test   rdx,rdx
  4ac692:	je     4abca5 
  4ac698:	mov    rax,rdx
  4ac69b:	sub    rax,rdi
  4ac69e:	jb     4ac8df 
  4ac6a4:	mov    r14,QWORD PTR [rsp+0x98]
  4ac6ac:	add    r14,rdi
  4ac6af:	mov    QWORD PTR [rsp+0x48],r14
  4ac6b4:	mov    QWORD PTR [rsp+0x50],rax
  4ac6b9:	jmp    4abca5 
  4ac6be:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ac6c6:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ac6ce:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ac6d6:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ac6de:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ac6e6:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ac6ee:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ac6f6:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ac6fe:	mov    QWORD PTR [rsp+0x240],0x0
  4ac70a:	xor    r12d,r12d
  4ac70d:	jmp    4ac71d 
  4ac70f:	nop
  4ac710:	inc    r12
  4ac713:	cmp    r12,0x4
  4ac717:	je     4ac8cd 
  4ac71d:	mov    rax,r12
  4ac720:	shl    rax,0x4
  4ac724:	lea    rdx,[rsp+0x200]
  4ac72c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ac730:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ac734:	mov    QWORD PTR [rsp+0xb8],r12
  4ac73c:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ac741:	cmp    r8,0x40
  4ac745:	jb     4ac800 
  4ac74b:	mov    rsi,QWORD PTR [r15+0x2b0]
  4ac752:	add    rsi,QWORD PTR [r15+0x270]
  4ac759:	mov    rdi,r8
  4ac75c:	shr    rdi,0x2
  4ac760:	cmp    rsi,rdi
  4ac763:	ja     4ac809 
  4ac769:	cmp    QWORD PTR [r15+0x298],0x0
  4ac771:	jne    4ac809 
  4ac777:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ac77f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ac787:	cmp    rdi,rbx
  4ac78a:	jae    4ac943 
  4ac790:	shl    rdi,0x4
  4ac794:	mov    rax,QWORD PTR [rsp+0xa0]
  4ac79c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4ac7a0:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4ac7a5:	mov    rcx,rdx
  4ac7a8:	sub    rcx,r8
  4ac7ab:	lea    rax,[rsp+0x120]
  4ac7b3:	mov    QWORD PTR [rsp+0x1d0],rax
  4ac7bb:	lea    rax,[rsp+0xb8]
  4ac7c3:	mov    QWORD PTR [rsp+0x1d8],rax
  4ac7cb:	lea    rax,[rsp+0x1c8]
  4ac7d3:	mov    QWORD PTR [rsp+0x1e0],rax
  4ac7db:	mov    QWORD PTR [rsp+0x1e8],r15
  4ac7e3:	mov    rdi,r15
  4ac7e6:	lea    r8,[rsp+0x1d0]
  4ac7ee:	lea    r9,[rip+0x1db26b]        # 687a60 
  4ac7f5:	call   6003c0 
  4ac7fa:	jmp    4ac710 
  4ac7ff:	nop
  4ac800:	test   r8,r8
  4ac803:	je     4ac710 
  4ac809:	add    rax,rsp
  4ac80c:	add    rax,0x18
  4ac810:	mov    rsi,QWORD PTR [rax]
  4ac813:	mov    r9d,0x1
  4ac819:	nop    DWORD PTR [rax+0x0]
  4ac820:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ac826:	movzx  eax,WORD PTR [rcx+rax*2]
  4ac82a:	add    rax,QWORD PTR [rcx+0x208]
  4ac831:	mov    edx,edx
  4ac833:	mov    edx,DWORD PTR [rax+rdx*4]
  4ac836:	cmp    edx,DWORD PTR [r15+0x218]
  4ac83d:	jb     4ac8bc 
  4ac83f:	mov    rax,QWORD PTR [rsp+0xb8]
  4ac847:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ac84f:	cmp    rdi,rbx
  4ac852:	jae    4ac904 
  4ac858:	mov    r10,rdi
  4ac85b:	shl    r10,0x4
  4ac85f:	mov    r11,QWORD PTR [rsp+0xa0]
  4ac867:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4ac86c:	shl    rax,0x4
  4ac870:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4ac875:	mov    r14,QWORD PTR [rsp+0x120]
  4ac87d:	mov    r11,QWORD PTR [rsp+0x128]
  4ac885:	mov    rax,QWORD PTR [r14+rdi*8]
  4ac889:	lea    r13,[rax+0x1]
  4ac88d:	mov    QWORD PTR [r14+rdi*8],r13
  4ac891:	cmp    rax,0x18
  4ac895:	jae    4ac8ef 
  4ac897:	sub    r10d,ebp
  4ac89a:	add    r10d,r9d
  4ac89d:	lea    rdi,[rdi+rdi*2]
  4ac8a1:	shl    rdi,0x6
  4ac8a5:	add    r11,rdi
  4ac8a8:	mov    DWORD PTR [r11+rax*8],edx
  4ac8ac:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ac8b2:	cmp    r13,0x18
  4ac8b6:	je     4ac710 
  4ac8bc:	cmp    r8,r9
  4ac8bf:	je     4ac710 
  4ac8c5:	inc    r9
  4ac8c8:	jmp    4ac820 
  4ac8cd:	add    rsp,0x248
  4ac8d4:	pop    rbx
  4ac8d5:	pop    r12
  4ac8d7:	pop    r13
  4ac8d9:	pop    r14
  4ac8db:	pop    r15
  4ac8dd:	pop    rbp
  4ac8de:	ret
  4ac8df:	lea    rcx,[rip+0x1db0d2]        # 6879b8 
  4ac8e6:	mov    rsi,rdx
  4ac8e9:	call   QWORD PTR [rip+0x1e3f89]        # 690878 
  4ac8ef:	lea    rdx,[rip+0x1dcff2]        # 6898e8 
  4ac8f6:	mov    esi,0x18
  4ac8fb:	mov    rdi,rax
  4ac8fe:	call   QWORD PTR [rip+0x1e3f3c]        # 690840 
  4ac904:	lea    rdx,[rip+0x1dcf4d]        # 689858 
  4ac90b:	mov    rsi,rbx
  4ac90e:	call   QWORD PTR [rip+0x1e3f2c]        # 690840 
  4ac914:	lea    rdx,[rip+0x1dcfcd]        # 6898e8 
  4ac91b:	mov    esi,0x18
  4ac920:	mov    rdi,rcx
  4ac923:	call   QWORD PTR [rip+0x1e3f17]        # 690840 
  4ac929:	mov    QWORD PTR [rsp+0x58],r14
  4ac92e:	lea    rdx,[rip+0x1dcf23]        # 689858 
  4ac935:	mov    rdi,QWORD PTR [rsp+0x58]
  4ac93a:	mov    rsi,rbx
  4ac93d:	call   QWORD PTR [rip+0x1e3efd]        # 690840 
  4ac943:	lea    rdx,[rip+0x1db086]        # 6879d0 
  4ac94a:	mov    rsi,rbx
  4ac94d:	call   QWORD PTR [rip+0x1e3eed]        # 690840 
  4ac953:	lea    r8,[rip+0x1e00ae]        # 68ca08 
  4ac95a:	mov    rsi,rcx
  4ac95d:	mov    rdx,rax
  4ac960:	call   QWORD PTR [rip+0x1e4072]        # 6909d8 
  4ac966:	lea    r8,[rip+0x1e00b3]        # 68ca20 
  4ac96d:	mov    rsi,rcx
  4ac970:	call   QWORD PTR [rip+0x1e4062]        # 6909d8 
