
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

0000000000596d20 :
  596d20:	push   rax
  596d21:	mov    rax,rdi
  596d24:	mov    rcx,QWORD PTR [rdi+0x10]
  596d28:	mov    rdi,QWORD PTR [rcx]
  596d2b:	cmp    rdi,0x3f
  596d2f:	ja     596d69 
  596d31:	mov    rax,QWORD PTR [rax]
  596d34:	mov    rcx,QWORD PTR [rax+0x8]
  596d38:	mov    r9,QWORD PTR [rax]
  596d3b:	mov    rax,QWORD PTR [r9+rdi*8]
  596d3f:	lea    r8,[rax+0x1]
  596d43:	mov    QWORD PTR [r9+rdi*8],r8
  596d47:	cmp    rax,0x18
  596d4b:	jae    596d7b 
  596d4d:	lea    rdi,[rdi+rdi*2]
  596d51:	shl    rdi,0x6
  596d55:	add    rcx,rdi
  596d58:	mov    DWORD PTR [rcx+rax*8],esi
  596d5b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  596d60:	cmp    r8,0x18
  596d64:	sete   al
  596d67:	pop    rcx
  596d68:	ret
  596d69:	lea    rdx,[rip+0x101ef8]        # 698c68 
  596d70:	mov    esi,0x40
  596d75:	call   QWORD PTR [rip+0x108e8d]        # 69fc08 
  596d7b:	lea    rdx,[rip+0x101efe]        # 698c80 
  596d82:	mov    esi,0x18
  596d87:	mov    rdi,rax
  596d8a:	call   QWORD PTR [rip+0x108e78]        # 69fc08 
