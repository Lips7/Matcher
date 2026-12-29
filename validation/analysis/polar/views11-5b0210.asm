
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

00000000005b0210 :
  5b0210:	push   rax
  5b0211:	mov    rax,rdi
  5b0214:	mov    rcx,QWORD PTR [rdi+0x10]
  5b0218:	mov    rdi,QWORD PTR [rcx]
  5b021b:	cmp    rdi,0x3f
  5b021f:	ja     5b0259 
  5b0221:	mov    rax,QWORD PTR [rax]
  5b0224:	mov    rcx,QWORD PTR [rax+0x8]
  5b0228:	mov    r9,QWORD PTR [rax]
  5b022b:	mov    rax,QWORD PTR [r9+rdi*8]
  5b022f:	lea    r8,[rax+0x1]
  5b0233:	mov    QWORD PTR [r9+rdi*8],r8
  5b0237:	cmp    rax,0x18
  5b023b:	jae    5b026b 
  5b023d:	lea    rdi,[rdi+rdi*2]
  5b0241:	shl    rdi,0x6
  5b0245:	add    rcx,rdi
  5b0248:	mov    DWORD PTR [rcx+rax*8],esi
  5b024b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  5b0250:	cmp    r8,0x18
  5b0254:	sete   al
  5b0257:	pop    rcx
  5b0258:	ret
  5b0259:	lea    rdx,[rip+0xe9590]        # 6997f0 
  5b0260:	mov    esi,0x40
  5b0265:	call   QWORD PTR [rip+0xf04c5]        # 6a0730 
  5b026b:	lea    rdx,[rip+0xe9596]        # 699808 
  5b0272:	mov    esi,0x18
  5b0277:	mov    rdi,rax
  5b027a:	call   QWORD PTR [rip+0xf04b0]        # 6a0730 
