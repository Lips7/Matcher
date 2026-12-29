
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000004add50 :
  4add50:	push   rbp
  4add51:	push   r15
  4add53:	push   r14
  4add55:	push   r13
  4add57:	push   r12
  4add59:	push   rbx
  4add5a:	sub    rsp,0x248
  4add61:	mov    rbx,rcx
  4add64:	mov    rbp,rdx
  4add67:	mov    r15,rdi
  4add6a:	mov    QWORD PTR [rsp+0xa8],r8
  4add72:	mov    QWORD PTR [rsp+0x120],r8
  4add7a:	mov    QWORD PTR [rsp+0x138],r9
  4add82:	mov    QWORD PTR [rsp+0x128],r9
  4add8a:	mov    QWORD PTR [rsp+0xc0],rdi
  4add92:	mov    DWORD PTR [rsp+0xc8],0x0
  4add9d:	mov    QWORD PTR [rsp+0xd0],rdi
  4adda5:	mov    DWORD PTR [rsp+0xd8],0x0
  4addb0:	mov    QWORD PTR [rsp+0xe0],rdi
  4addb8:	mov    DWORD PTR [rsp+0xe8],0x0
  4addc3:	mov    QWORD PTR [rsp+0xf0],rdi
  4addcb:	mov    DWORD PTR [rsp+0xf8],0x0
  4addd6:	pxor   xmm0,xmm0
  4addda:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4adde3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4addec:	mov    QWORD PTR [rsp+0x18],0x1
  4addf5:	mov    QWORD PTR [rsp+0x20],0x0
  4addfe:	mov    QWORD PTR [rsp+0x28],0x1
  4ade07:	mov    QWORD PTR [rsp+0x30],0x0
  4ade10:	mov    QWORD PTR [rsp+0x38],0x1
  4ade19:	mov    QWORD PTR [rsp+0x40],0x0
  4ade22:	mov    QWORD PTR [rsp+0x48],0x1
  4ade2b:	mov    QWORD PTR [rsp+0x50],0x0
  4ade34:	mov    r13,rcx
  4ade37:	shl    r13,0x4
  4ade3b:	add    r13,rdx
  4ade3e:	xor    r11d,r11d
  4ade41:	mov    QWORD PTR [rsp+0xa0],rdx
  4ade49:	mov    DWORD PTR [rsp+0x74],esi
  4ade4d:	mov    QWORD PTR [rsp+0x130],r13
  4ade55:	test   sil,0x1
  4ade59:	je     4ae090 
  4ade5f:	mov    eax,0x4
  4ade64:	xor    r12d,r12d
  4ade67:	movabs rsi,0x8080808080808080
  4ade71:	lea    r8,[r12*8+0x4]
  4ade79:	inc    r12
  4ade7c:	neg    rax
  4ade7f:	nop
  4ade80:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ade86:	je     4adeb3 
  4ade88:	add    r8,0x8
  4ade8c:	lea    rcx,[rax+r12*1]
  4ade90:	inc    rcx
  4ade93:	inc    r12
  4ade96:	cmp    rcx,0x1
  4ade9a:	jne    4ade80 
  4ade9c:	jmp    4ae170 
  4adea1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adeb0:	inc    r11
  4adeb3:	cmp    rbp,r13
  4adeb6:	je     4ae86e 
  4adebc:	mov    rax,rbp
  4adebf:	add    rbp,0x10
  4adec3:	mov    rcx,QWORD PTR [rax+0x8]
  4adec7:	lea    rdx,[rcx-0x1]
  4adecb:	cmp    rdx,0xffe
  4aded2:	ja     4adeb0 
  4aded4:	mov    rdi,QWORD PTR [rax]
  4aded7:	cmp    BYTE PTR [rdi],0x0
  4adeda:	js     4ae07e 
  4adee0:	mov    r14,r11
  4adee3:	mov    edx,ecx
  4adee5:	and    edx,0xfc0
  4adeeb:	lea    r9,[rdi+rdx*1]
  4adeef:	test   rdx,rdx
  4adef2:	je     4adf42 
  4adef4:	xor    eax,eax
  4adef6:	cs nop WORD PTR [rax+rax*1+0x0]
  4adf00:	lea    r10,[rdi+rax*1]
  4adf04:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4adf09:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4adf0f:	por    xmm1,xmm0
  4adf13:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4adf19:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4adf1f:	por    xmm2,xmm0
  4adf23:	por    xmm2,xmm1
  4adf27:	pmovmskb r11d,xmm2
  4adf2c:	test   r11d,r11d
  4adf2f:	jne    4ae020 
  4adf35:	add    rax,0x40
  4adf39:	add    r10,0x40
  4adf3d:	cmp    r10,r9
  4adf40:	jne    4adf00 
  4adf42:	mov    rax,rcx
  4adf45:	and    rax,0x38
  4adf49:	mov    r11,r14
  4adf4c:	je     4adf73 
  4adf4e:	xor    r10d,r10d
  4adf51:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adf60:	test   QWORD PTR [r9+r10*1],rsi
  4adf64:	jne    4adff7 
  4adf6a:	add    r10,0x8
  4adf6e:	cmp    rax,r10
  4adf71:	jne    4adf60 
  4adf73:	mov    r10d,ecx
  4adf76:	and    r10d,0x7
  4adf7a:	je     4adeb0 
  4adf80:	cmp    BYTE PTR [r9+rax*1],0x0
  4adf85:	js     4adff7 
  4adf87:	cmp    r10d,0x1
  4adf8b:	je     4adeb0 
  4adf91:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4adf97:	js     4adff7 
  4adf99:	cmp    r10d,0x2
  4adf9d:	je     4adeb0 
  4adfa3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4adfa9:	js     4adff7 
  4adfab:	cmp    r10d,0x3
  4adfaf:	je     4adeb0 
  4adfb5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4adfbb:	js     4adff7 
  4adfbd:	cmp    r10d,0x4
  4adfc1:	je     4adeb0 
  4adfc7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4adfcd:	js     4adff7 
  4adfcf:	cmp    r10d,0x5
  4adfd3:	je     4adeb0 
  4adfd9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4adfdf:	js     4adff7 
  4adfe1:	cmp    r10d,0x6
  4adfe5:	je     4adeb0 
  4adfeb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4adff1:	jns    4adeb0 
  4adff7:	test   rdx,rdx
  4adffa:	je     4ae00b 
  4adffc:	cmp    rdx,rcx
  4adfff:	je     4ae00b 
  4ae001:	cmp    BYTE PTR [r9],0xc0
  4ae005:	jl     4aeb16 
  4ae00b:	and    ecx,0x3f
  4ae00e:	mov    r10,r9
  4ae011:	jmp    4ae041 
  4ae013:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae020:	test   rax,rax
  4ae023:	mov    r11,r14
  4ae026:	je     4ae03e 
  4ae028:	cmp    rcx,rax
  4ae02b:	jbe    4ae038 
  4ae02d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ae031:	jge    4ae03e 
  4ae033:	jmp    4aeb03 
  4ae038:	jne    4aeb03 
  4ae03e:	sub    rcx,rax
  4ae041:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ae04d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4ae055:	inc    r11
  4ae058:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4ae05d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4ae062:	cmp    r12,0x5
  4ae066:	mov    eax,0x4
  4ae06b:	cmovae rax,r12
  4ae06f:	cmp    r12,0x3
  4ae073:	jbe    4ade71 
  4ae079:	jmp    4ae170 
  4ae07e:	mov    r10,rdi
  4ae081:	jmp    4ae041 
  4ae083:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae090:	mov    edx,0x4
  4ae095:	xor    eax,eax
  4ae097:	lea    rcx,[rax*8+0x4]
  4ae09f:	inc    rax
  4ae0a2:	neg    rdx
  4ae0a5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae0b0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4ae0b6:	je     4ae0e0 
  4ae0b8:	add    rcx,0x8
  4ae0bc:	lea    rdi,[rdx+rax*1]
  4ae0c0:	inc    rdi
  4ae0c3:	inc    rax
  4ae0c6:	cmp    rdi,0x1
  4ae0ca:	jne    4ae0b0 
  4ae0cc:	jmp    4ae170 
  4ae0d1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae0e0:	cmp    rbp,r13
  4ae0e3:	je     4ae86e 
  4ae0e9:	mov    r9,r11
  4ae0ec:	mov    rdi,rbp
  4ae0ef:	nop
  4ae0f0:	mov    rdx,QWORD PTR [rdi+0x8]
  4ae0f4:	lea    r8,[rdx-0x1]
  4ae0f8:	cmp    r8,0xffe
  4ae0ff:	jbe    4ae120 
  4ae101:	add    rdi,0x10
  4ae105:	inc    r9
  4ae108:	cmp    rdi,r13
  4ae10b:	jne    4ae0f0 
  4ae10d:	jmp    4ae86e 
  4ae112:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae120:	mov    r8,QWORD PTR [rdi]
  4ae123:	lea    r11,[r9+0x1]
  4ae127:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4ae132:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4ae13a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4ae13f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4ae144:	cmp    rax,0x5
  4ae148:	mov    edx,0x4
  4ae14d:	cmovae rdx,rax
  4ae151:	lea    rbp,[rdi+0x10]
  4ae155:	cmp    rax,0x3
  4ae159:	jbe    4ae097 
  4ae15f:	inc    r9
  4ae162:	add    rdi,0x10
  4ae166:	mov    r11,r9
  4ae169:	mov    rbp,rdi
  4ae16c:	nop    DWORD PTR [rax+0x0]
  4ae170:	mov    r14,QWORD PTR [rsp+0x18]
  4ae175:	mov    rdx,QWORD PTR [rsp+0x20]
  4ae17a:	mov    r12,QWORD PTR [rsp+0x28]
  4ae17f:	mov    r8,QWORD PTR [rsp+0x30]
  4ae184:	mov    r9,QWORD PTR [rsp+0x38]
  4ae189:	mov    rdi,QWORD PTR [rsp+0x40]
  4ae18e:	mov    rax,QWORD PTR [rsp+0x48]
  4ae193:	mov    QWORD PTR [rsp+0x98],rax
  4ae19b:	cmp    rdx,r8
  4ae19e:	mov    rsi,r8
  4ae1a1:	cmovb  rsi,rdx
  4ae1a5:	mov    rcx,QWORD PTR [rsp+0x50]
  4ae1aa:	cmp    rsi,rdi
  4ae1ad:	mov    QWORD PTR [rsp+0x10],rdi
  4ae1b2:	cmovae rsi,rdi
  4ae1b6:	cmp    rsi,rcx
  4ae1b9:	cmovae rsi,rcx
  4ae1bd:	test   rsi,rsi
  4ae1c0:	mov    QWORD PTR [rsp+0x60],r9
  4ae1c5:	je     4ae6a0 
  4ae1cb:	mov    QWORD PTR [rsp+0x8],r8
  4ae1d0:	mov    QWORD PTR [rsp+0x148],rbp
  4ae1d8:	mov    QWORD PTR [rsp+0x150],r11
  4ae1e0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4ae1e8:	mov    rdi,QWORD PTR [rsp+0x100]
  4ae1f0:	mov    r8,QWORD PTR [rsp+0x108]
  4ae1f8:	mov    r11,rdi
  4ae1fb:	shl    r11,0x4
  4ae1ff:	mov    rax,QWORD PTR [rsp+0xa0]
  4ae207:	add    r11,rax
  4ae20a:	mov    QWORD PTR [rsp+0x1a8],r11
  4ae212:	mov    r11,r8
  4ae215:	shl    r11,0x4
  4ae219:	add    r11,rax
  4ae21c:	mov    QWORD PTR [rsp+0x1a0],r11
  4ae224:	mov    r11,QWORD PTR [rsp+0x110]
  4ae22c:	mov    r13,r11
  4ae22f:	shl    r13,0x4
  4ae233:	add    r13,rax
  4ae236:	mov    QWORD PTR [rsp+0x188],r13
  4ae23e:	mov    r13,QWORD PTR [rsp+0x118]
  4ae246:	mov    rbp,r13
  4ae249:	shl    rbp,0x4
  4ae24d:	add    rbp,rax
  4ae250:	mov    QWORD PTR [rsp+0x170],rbp
  4ae258:	mov    QWORD PTR [rsp+0x58],rdi
  4ae25d:	lea    rdi,[rdi+rdi*2]
  4ae261:	shl    rdi,0x6
  4ae265:	mov    rax,QWORD PTR [rsp+0x138]
  4ae26d:	add    rdi,rax
  4ae270:	mov    QWORD PTR [rsp+0x190],rdi
  4ae278:	mov    QWORD PTR [rsp+0x1b0],r8
  4ae280:	lea    rdi,[r8+r8*2]
  4ae284:	shl    rdi,0x6
  4ae288:	add    rdi,rax
  4ae28b:	mov    QWORD PTR [rsp+0x178],rdi
  4ae293:	mov    QWORD PTR [rsp+0x198],r11
  4ae29b:	lea    rdi,[r11+r11*2]
  4ae29f:	shl    rdi,0x6
  4ae2a3:	add    rdi,rax
  4ae2a6:	mov    QWORD PTR [rsp+0x168],rdi
  4ae2ae:	mov    QWORD PTR [rsp+0x180],r13
  4ae2b6:	lea    rdi,[r13*2+0x0]
  4ae2be:	add    rdi,r13
  4ae2c1:	shl    rdi,0x6
  4ae2c5:	add    rdi,rax
  4ae2c8:	mov    QWORD PTR [rsp+0x160],rdi
  4ae2d0:	mov    QWORD PTR [rsp+0x140],rsi
  4ae2d8:	neg    rsi
  4ae2db:	mov    QWORD PTR [rsp+0x1b8],rsi
  4ae2e3:	neg    ecx
  4ae2e5:	movzx  eax,cx
  4ae2e8:	mov    QWORD PTR [rsp+0x158],rax
  4ae2f0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4ae2f8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4ae2ff:	mov    r8d,DWORD PTR [rsp+0xf8]
  4ae307:	mov    rsi,QWORD PTR [r15+0x208]
  4ae30e:	mov    rcx,rdx
  4ae311:	mov    edx,DWORD PTR [r15+0x218]
  4ae318:	mov    edi,0x1
  4ae31d:	mov    QWORD PTR [rsp+0x78],r9
  4ae322:	mov    QWORD PTR [rsp+0x80],r12
  4ae32a:	mov    QWORD PTR [rsp+0x1c0],r14
  4ae332:	mov    QWORD PTR [rsp+0x88],r14
  4ae33a:	mov    QWORD PTR [rsp+0x90],rcx
  4ae342:	mov    QWORD PTR [rsp+0xb0],rcx
  4ae34a:	mov    rax,QWORD PTR [rsp+0xa8]
  4ae352:	mov    r13,r9
  4ae355:	mov    QWORD PTR [rsp+0x68],r12
  4ae35a:	jmp    4ae384 
  4ae35c:	nop    DWORD PTR [rax+0x0]
  4ae360:	test   r9b,r9b
  4ae363:	jne    4ae73f 
  4ae369:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4ae371:	add    rcx,rdi
  4ae374:	inc    rcx
  4ae377:	inc    rdi
  4ae37a:	cmp    rcx,0x1
  4ae37e:	je     4ae6f0 
  4ae384:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4ae38c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ae391:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae396:	mov    r9d,r10d
  4ae399:	add    rcx,rsi
  4ae39c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4ae3a0:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4ae3a6:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae3ab:	mov    r9d,r11d
  4ae3ae:	add    rcx,rsi
  4ae3b1:	mov    r11d,DWORD PTR [rcx+r9*4]
  4ae3b5:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4ae3bb:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae3c0:	mov    r9d,ebp
  4ae3c3:	add    rcx,rsi
  4ae3c6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4ae3ca:	mov    rcx,QWORD PTR [rsp+0x98]
  4ae3d2:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ae3d7:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ae3dc:	mov    r8d,r8d
  4ae3df:	add    rcx,rsi
  4ae3e2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4ae3e6:	cmp    r8d,edx
  4ae3e9:	jae    4ae400 
  4ae3eb:	cmp    ebp,edx
  4ae3ed:	jae    4ae400 
  4ae3ef:	cmp    r10d,edx
  4ae3f2:	jae    4ae400 
  4ae3f4:	cmp    r11d,edx
  4ae3f7:	jb     4ae369 
  4ae3fd:	nop    DWORD PTR [rax]
  4ae400:	cmp    r10d,edx
  4ae403:	jae    4ae420 
  4ae405:	xor    r9d,r9d
  4ae408:	cmp    r11d,DWORD PTR [r15+0x218]
  4ae40f:	jae    4ae4bf 
  4ae415:	jmp    4ae535 
  4ae41a:	nop    WORD PTR [rax+rax*1+0x0]
  4ae420:	mov    r14,QWORD PTR [rsp+0x58]
  4ae425:	cmp    r14,rbx
  4ae428:	jae    4aeade 
  4ae42e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4ae436:	mov    r9,QWORD PTR [rcx+0x8]
  4ae43a:	mov    rcx,QWORD PTR [rax+r14*8]
  4ae43e:	lea    r12,[rcx+0x1]
  4ae442:	mov    QWORD PTR [rax+r14*8],r12
  4ae446:	cmp    rcx,0x18
  4ae44a:	jae    4aeac4 
  4ae450:	sub    r9d,DWORD PTR [rsp+0xb0]
  4ae458:	add    r9d,edi
  4ae45b:	mov    r14,QWORD PTR [rsp+0x190]
  4ae463:	mov    DWORD PTR [r14+rcx*8],r10d
  4ae467:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4ae46d:	cmp    r12,0x18
  4ae471:	jne    4ae4ae 
  4ae473:	mov    r9b,0x1
  4ae476:	mov    ecx,0x1
  4ae47b:	mov    QWORD PTR [rsp+0x88],rcx
  4ae483:	mov    QWORD PTR [rsp+0x90],0x0
  4ae48f:	mov    QWORD PTR [rsp+0xb0],0x0
  4ae49b:	mov    r12,QWORD PTR [rsp+0x68]
  4ae4a0:	cmp    r11d,DWORD PTR [r15+0x218]
  4ae4a7:	jae    4ae4bf 
  4ae4a9:	jmp    4ae535 
  4ae4ae:	xor    r9d,r9d
  4ae4b1:	mov    r12,QWORD PTR [rsp+0x68]
  4ae4b6:	cmp    r11d,DWORD PTR [r15+0x218]
  4ae4bd:	jb     4ae535 
  4ae4bf:	mov    r14,QWORD PTR [rsp+0x1b0]
  4ae4c7:	cmp    r14,rbx
  4ae4ca:	jae    4aead9 
  4ae4d0:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4ae4d8:	mov    r13,QWORD PTR [rcx+0x8]
  4ae4dc:	mov    rcx,QWORD PTR [rax+r14*8]
  4ae4e0:	lea    r12,[rcx+0x1]
  4ae4e4:	mov    QWORD PTR [rax+r14*8],r12
  4ae4e8:	cmp    rcx,0x17
  4ae4ec:	ja     4aeac4 
  4ae4f2:	sub    r13d,DWORD PTR [rsp+0x8]
  4ae4f7:	add    r13d,edi
  4ae4fa:	mov    r14,QWORD PTR [rsp+0x178]
  4ae502:	mov    DWORD PTR [r14+rcx*8],r11d
  4ae506:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ae50c:	cmp    r12,0x18
  4ae510:	mov    r13,QWORD PTR [rsp+0x60]
  4ae515:	mov    r12,QWORD PTR [rsp+0x68]
  4ae51a:	jne    4ae535 
  4ae51c:	mov    r9b,0x1
  4ae51f:	mov    ecx,0x1
  4ae524:	mov    QWORD PTR [rsp+0x80],rcx
  4ae52c:	mov    QWORD PTR [rsp+0x8],0x0
  4ae535:	cmp    ebp,DWORD PTR [r15+0x218]
  4ae53c:	jb     4ae5b1 
  4ae53e:	mov    r14,QWORD PTR [rsp+0x198]
  4ae546:	cmp    r14,rbx
  4ae549:	jae    4aead9 
  4ae54f:	mov    rcx,QWORD PTR [rsp+0x188]
  4ae557:	mov    r13,QWORD PTR [rcx+0x8]
  4ae55b:	mov    rcx,QWORD PTR [rax+r14*8]
  4ae55f:	lea    r12,[rcx+0x1]
  4ae563:	mov    QWORD PTR [rax+r14*8],r12
  4ae567:	cmp    rcx,0x17
  4ae56b:	ja     4aeac4 
  4ae571:	sub    r13d,DWORD PTR [rsp+0x10]
  4ae576:	add    r13d,edi
  4ae579:	mov    r14,QWORD PTR [rsp+0x168]
  4ae581:	mov    DWORD PTR [r14+rcx*8],ebp
  4ae585:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ae58b:	cmp    r12,0x18
  4ae58f:	mov    r13,QWORD PTR [rsp+0x60]
  4ae594:	mov    r12,QWORD PTR [rsp+0x68]
  4ae599:	jne    4ae5b1 
  4ae59b:	mov    r9b,0x1
  4ae59e:	mov    ecx,0x1
  4ae5a3:	mov    QWORD PTR [rsp+0x78],rcx
  4ae5a8:	mov    QWORD PTR [rsp+0x10],0x0
  4ae5b1:	cmp    r8d,DWORD PTR [r15+0x218]
  4ae5b8:	jb     4ae360 
  4ae5be:	mov    r14,QWORD PTR [rsp+0x180]
  4ae5c6:	cmp    r14,rbx
  4ae5c9:	jae    4aead9 
  4ae5cf:	mov    rcx,QWORD PTR [rsp+0x170]
  4ae5d7:	mov    r13,QWORD PTR [rcx+0x8]
  4ae5db:	mov    rcx,QWORD PTR [rax+r14*8]
  4ae5df:	lea    r12,[rcx+0x1]
  4ae5e3:	mov    QWORD PTR [rax+r14*8],r12
  4ae5e7:	cmp    rcx,0x17
  4ae5eb:	ja     4aeac4 
  4ae5f1:	mov    rax,QWORD PTR [rsp+0x158]
  4ae5f9:	add    eax,edi
  4ae5fb:	add    r13d,eax
  4ae5fe:	mov    rax,QWORD PTR [rsp+0x160]
  4ae606:	mov    DWORD PTR [rax+rcx*8],r8d
  4ae60a:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4ae610:	cmp    r12,0x18
  4ae614:	mov    rax,QWORD PTR [rsp+0xa8]
  4ae61c:	mov    r13,QWORD PTR [rsp+0x60]
  4ae621:	mov    r12,QWORD PTR [rsp+0x68]
  4ae626:	jne    4ae360 
  4ae62c:	mov    r14,QWORD PTR [rsp+0x88]
  4ae634:	mov    QWORD PTR [rsp+0x18],r14
  4ae639:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae641:	mov    QWORD PTR [rsp+0x20],rdx
  4ae646:	mov    rax,QWORD PTR [rsp+0x8]
  4ae64b:	mov    QWORD PTR [rsp+0x30],rax
  4ae650:	mov    r12,QWORD PTR [rsp+0x80]
  4ae658:	mov    QWORD PTR [rsp+0x28],r12
  4ae65d:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae662:	mov    QWORD PTR [rsp+0x40],rcx
  4ae667:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae66c:	mov    QWORD PTR [rsp+0x38],rsi
  4ae671:	mov    QWORD PTR [rsp+0x48],0x1
  4ae67a:	mov    QWORD PTR [rsp+0x50],0x0
  4ae683:	mov    eax,0x1
  4ae688:	mov    QWORD PTR [rsp+0x98],rax
  4ae690:	jmp    4ae784 
  4ae695:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae6a0:	xor    edi,edi
  4ae6a2:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae6a7:	mov    esi,DWORD PTR [rsp+0x74]
  4ae6ab:	test   rdx,rdx
  4ae6ae:	jne    4ae7d2 
  4ae6b4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae6c0:	test   r8,r8
  4ae6c3:	jne    4ae7f4 
  4ae6c9:	test   rcx,rcx
  4ae6cc:	jne    4ae819 
  4ae6d2:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae6d7:	test   rdx,rdx
  4ae6da:	jne    4ae848 
  4ae6e0:	jmp    4ade55 
  4ae6e5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ae6f0:	mov    r14,QWORD PTR [rsp+0x88]
  4ae6f8:	mov    QWORD PTR [rsp+0x18],r14
  4ae6fd:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae705:	mov    QWORD PTR [rsp+0x20],rdx
  4ae70a:	mov    rax,QWORD PTR [rsp+0x8]
  4ae70f:	mov    QWORD PTR [rsp+0x30],rax
  4ae714:	mov    r12,QWORD PTR [rsp+0x80]
  4ae71c:	mov    QWORD PTR [rsp+0x28],r12
  4ae721:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae726:	mov    QWORD PTR [rsp+0x40],rcx
  4ae72b:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae730:	mov    QWORD PTR [rsp+0x38],rsi
  4ae735:	mov    rdi,QWORD PTR [rsp+0x140]
  4ae73d:	jmp    4ae784 
  4ae73f:	mov    r14,QWORD PTR [rsp+0x88]
  4ae747:	mov    QWORD PTR [rsp+0x18],r14
  4ae74c:	mov    rdx,QWORD PTR [rsp+0x90]
  4ae754:	mov    QWORD PTR [rsp+0x20],rdx
  4ae759:	mov    rax,QWORD PTR [rsp+0x8]
  4ae75e:	mov    QWORD PTR [rsp+0x30],rax
  4ae763:	mov    r12,QWORD PTR [rsp+0x80]
  4ae76b:	mov    QWORD PTR [rsp+0x28],r12
  4ae770:	mov    rcx,QWORD PTR [rsp+0x10]
  4ae775:	mov    QWORD PTR [rsp+0x40],rcx
  4ae77a:	mov    rsi,QWORD PTR [rsp+0x78]
  4ae77f:	mov    QWORD PTR [rsp+0x38],rsi
  4ae784:	mov    DWORD PTR [rsp+0xc8],r10d
  4ae78c:	mov    DWORD PTR [rsp+0xd8],r11d
  4ae794:	mov    DWORD PTR [rsp+0xe8],ebp
  4ae79b:	mov    DWORD PTR [rsp+0xf8],r8d
  4ae7a3:	mov    QWORD PTR [rsp+0x60],rsi
  4ae7a8:	mov    esi,DWORD PTR [rsp+0x74]
  4ae7ac:	mov    r13,QWORD PTR [rsp+0x130]
  4ae7b4:	mov    r11,QWORD PTR [rsp+0x150]
  4ae7bc:	mov    rbp,QWORD PTR [rsp+0x148]
  4ae7c4:	mov    r8,QWORD PTR [rsp+0x8]
  4ae7c9:	test   rdx,rdx
  4ae7cc:	je     4ae6c0 
  4ae7d2:	mov    rax,rdx
  4ae7d5:	sub    rax,rdi
  4ae7d8:	jb     4aea8f 
  4ae7de:	add    r14,rdi
  4ae7e1:	mov    QWORD PTR [rsp+0x18],r14
  4ae7e6:	mov    QWORD PTR [rsp+0x20],rax
  4ae7eb:	test   r8,r8
  4ae7ee:	je     4ae6c9 
  4ae7f4:	mov    rax,r8
  4ae7f7:	mov    rdx,r8
  4ae7fa:	sub    rax,rdi
  4ae7fd:	jb     4aea8f 
  4ae803:	add    r12,rdi
  4ae806:	mov    QWORD PTR [rsp+0x28],r12
  4ae80b:	mov    QWORD PTR [rsp+0x30],rax
  4ae810:	test   rcx,rcx
  4ae813:	je     4ae6d2 
  4ae819:	mov    rax,rcx
  4ae81c:	mov    rdx,rcx
  4ae81f:	sub    rax,rdi
  4ae822:	jb     4aea8f 
  4ae828:	mov    rcx,QWORD PTR [rsp+0x60]
  4ae82d:	add    rcx,rdi
  4ae830:	mov    QWORD PTR [rsp+0x38],rcx
  4ae835:	mov    QWORD PTR [rsp+0x40],rax
  4ae83a:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae83f:	test   rdx,rdx
  4ae842:	je     4ade55 
  4ae848:	mov    rax,rdx
  4ae84b:	sub    rax,rdi
  4ae84e:	jb     4aea8f 
  4ae854:	mov    r14,QWORD PTR [rsp+0x98]
  4ae85c:	add    r14,rdi
  4ae85f:	mov    QWORD PTR [rsp+0x48],r14
  4ae864:	mov    QWORD PTR [rsp+0x50],rax
  4ae869:	jmp    4ade55 
  4ae86e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ae876:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ae87e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ae886:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ae88e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ae896:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ae89e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ae8a6:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ae8ae:	mov    QWORD PTR [rsp+0x240],0x0
  4ae8ba:	xor    r12d,r12d
  4ae8bd:	jmp    4ae8cd 
  4ae8bf:	nop
  4ae8c0:	inc    r12
  4ae8c3:	cmp    r12,0x4
  4ae8c7:	je     4aea7d 
  4ae8cd:	mov    rax,r12
  4ae8d0:	shl    rax,0x4
  4ae8d4:	lea    rdx,[rsp+0x200]
  4ae8dc:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ae8e0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ae8e4:	mov    QWORD PTR [rsp+0xb8],r12
  4ae8ec:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ae8f1:	cmp    r8,0x40
  4ae8f5:	jb     4ae9b0 
  4ae8fb:	mov    rsi,QWORD PTR [r15+0x2b0]
  4ae902:	add    rsi,QWORD PTR [r15+0x270]
  4ae909:	mov    rdi,r8
  4ae90c:	shr    rdi,0x2
  4ae910:	cmp    rsi,rdi
  4ae913:	ja     4ae9b9 
  4ae919:	cmp    QWORD PTR [r15+0x298],0x0
  4ae921:	jne    4ae9b9 
  4ae927:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ae92f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ae937:	cmp    rdi,rbx
  4ae93a:	jae    4aeaf3 
  4ae940:	shl    rdi,0x4
  4ae944:	mov    rax,QWORD PTR [rsp+0xa0]
  4ae94c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4ae950:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4ae955:	mov    rcx,rdx
  4ae958:	sub    rcx,r8
  4ae95b:	lea    rax,[rsp+0x120]
  4ae963:	mov    QWORD PTR [rsp+0x1d0],rax
  4ae96b:	lea    rax,[rsp+0xb8]
  4ae973:	mov    QWORD PTR [rsp+0x1d8],rax
  4ae97b:	lea    rax,[rsp+0x1c8]
  4ae983:	mov    QWORD PTR [rsp+0x1e0],rax
  4ae98b:	mov    QWORD PTR [rsp+0x1e8],r15
  4ae993:	mov    rdi,r15
  4ae996:	lea    r8,[rsp+0x1d0]
  4ae99e:	lea    r9,[rip+0x1e81bb]        # 696b60 
  4ae9a5:	call   60f2c0 
  4ae9aa:	jmp    4ae8c0 
  4ae9af:	nop
  4ae9b0:	test   r8,r8
  4ae9b3:	je     4ae8c0 
  4ae9b9:	add    rax,rsp
  4ae9bc:	add    rax,0x18
  4ae9c0:	mov    rsi,QWORD PTR [rax]
  4ae9c3:	mov    r9d,0x1
  4ae9c9:	nop    DWORD PTR [rax+0x0]
  4ae9d0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ae9d6:	movzx  eax,WORD PTR [rcx+rax*2]
  4ae9da:	add    rax,QWORD PTR [rcx+0x208]
  4ae9e1:	mov    edx,edx
  4ae9e3:	mov    edx,DWORD PTR [rax+rdx*4]
  4ae9e6:	cmp    edx,DWORD PTR [r15+0x218]
  4ae9ed:	jb     4aea6c 
  4ae9ef:	mov    rax,QWORD PTR [rsp+0xb8]
  4ae9f7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ae9ff:	cmp    rdi,rbx
  4aea02:	jae    4aeab4 
  4aea08:	mov    r10,rdi
  4aea0b:	shl    r10,0x4
  4aea0f:	mov    r11,QWORD PTR [rsp+0xa0]
  4aea17:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4aea1c:	shl    rax,0x4
  4aea20:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4aea25:	mov    r14,QWORD PTR [rsp+0x120]
  4aea2d:	mov    r11,QWORD PTR [rsp+0x128]
  4aea35:	mov    rax,QWORD PTR [r14+rdi*8]
  4aea39:	lea    r13,[rax+0x1]
  4aea3d:	mov    QWORD PTR [r14+rdi*8],r13
  4aea41:	cmp    rax,0x18
  4aea45:	jae    4aea9f 
  4aea47:	sub    r10d,ebp
  4aea4a:	add    r10d,r9d
  4aea4d:	lea    rdi,[rdi+rdi*2]
  4aea51:	shl    rdi,0x6
  4aea55:	add    r11,rdi
  4aea58:	mov    DWORD PTR [r11+rax*8],edx
  4aea5c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4aea62:	cmp    r13,0x18
  4aea66:	je     4ae8c0 
  4aea6c:	cmp    r8,r9
  4aea6f:	je     4ae8c0 
  4aea75:	inc    r9
  4aea78:	jmp    4ae9d0 
  4aea7d:	add    rsp,0x248
  4aea84:	pop    rbx
  4aea85:	pop    r12
  4aea87:	pop    r13
  4aea89:	pop    r14
  4aea8b:	pop    r15
  4aea8d:	pop    rbp
  4aea8e:	ret
  4aea8f:	lea    rcx,[rip+0x1e8022]        # 696ab8 
  4aea96:	mov    rsi,rdx
  4aea99:	call   QWORD PTR [rip+0x1f1369]        # 69fe08 
  4aea9f:	lea    rdx,[rip+0x1ea3d2]        # 698e78 
  4aeaa6:	mov    esi,0x18
  4aeaab:	mov    rdi,rax
  4aeaae:	call   QWORD PTR [rip+0x1f131c]        # 69fdd0 
  4aeab4:	lea    rdx,[rip+0x1ea32d]        # 698de8 
  4aeabb:	mov    rsi,rbx
  4aeabe:	call   QWORD PTR [rip+0x1f130c]        # 69fdd0 
  4aeac4:	lea    rdx,[rip+0x1ea3ad]        # 698e78 
  4aeacb:	mov    esi,0x18
  4aead0:	mov    rdi,rcx
  4aead3:	call   QWORD PTR [rip+0x1f12f7]        # 69fdd0 
  4aead9:	mov    QWORD PTR [rsp+0x58],r14
  4aeade:	lea    rdx,[rip+0x1ea303]        # 698de8 
  4aeae5:	mov    rdi,QWORD PTR [rsp+0x58]
  4aeaea:	mov    rsi,rbx
  4aeaed:	call   QWORD PTR [rip+0x1f12dd]        # 69fdd0 
  4aeaf3:	lea    rdx,[rip+0x1e7fd6]        # 696ad0 
  4aeafa:	mov    rsi,rbx
  4aeafd:	call   QWORD PTR [rip+0x1f12cd]        # 69fdd0 
  4aeb03:	lea    r8,[rip+0x1ed48e]        # 69bf98 
  4aeb0a:	mov    rsi,rcx
  4aeb0d:	mov    rdx,rax
  4aeb10:	call   QWORD PTR [rip+0x1f1452]        # 69ff68 
  4aeb16:	lea    r8,[rip+0x1ed493]        # 69bfb0 
  4aeb1d:	mov    rsi,rcx
  4aeb20:	call   QWORD PTR [rip+0x1f1442]        # 69ff68 
