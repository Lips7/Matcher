
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

00000000005af080 :
  5af080:	push   rax
  5af081:	mov    rax,rdi
  5af084:	mov    rcx,QWORD PTR [rdi+0x10]
  5af088:	mov    rdi,QWORD PTR [rcx]
  5af08b:	cmp    rdi,0x3f
  5af08f:	ja     5af0c9 
  5af091:	mov    rax,QWORD PTR [rax]
  5af094:	mov    rcx,QWORD PTR [rax+0x8]
  5af098:	mov    r9,QWORD PTR [rax]
  5af09b:	mov    rax,QWORD PTR [r9+rdi*8]
  5af09f:	lea    r8,[rax+0x1]
  5af0a3:	mov    QWORD PTR [r9+rdi*8],r8
  5af0a7:	cmp    rax,0x18
  5af0ab:	jae    5af0db 
  5af0ad:	lea    rdi,[rdi+rdi*2]
  5af0b1:	shl    rdi,0x6
  5af0b5:	add    rcx,rdi
  5af0b8:	mov    DWORD PTR [rcx+rax*8],esi
  5af0bb:	mov    WORD PTR [rcx+rax*8+0x4],dx
  5af0c0:	cmp    r8,0x18
  5af0c4:	sete   al
  5af0c7:	pop    rcx
  5af0c8:	ret
  5af0c9:	lea    rdx,[rip+0xe9b98]        # 698c68 
  5af0d0:	mov    esi,0x40
  5af0d5:	call   QWORD PTR [rip+0xf0b2d]        # 69fc08 
  5af0db:	lea    rdx,[rip+0xe9b9e]        # 698c80 
  5af0e2:	mov    esi,0x18
  5af0e7:	mov    rdi,rax
  5af0ea:	call   QWORD PTR [rip+0xf0b18]        # 69fc08 
