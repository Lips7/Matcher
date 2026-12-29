
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

0000000000595b70 :
  595b70:	push   rax
  595b71:	mov    rax,rdi
  595b74:	mov    rcx,QWORD PTR [rdi+0x10]
  595b78:	mov    rdi,QWORD PTR [rcx]
  595b7b:	cmp    rdi,0x3f
  595b7f:	ja     595bb9 
  595b81:	mov    rax,QWORD PTR [rax]
  595b84:	mov    rcx,QWORD PTR [rax+0x8]
  595b88:	mov    r9,QWORD PTR [rax]
  595b8b:	mov    rax,QWORD PTR [r9+rdi*8]
  595b8f:	lea    r8,[rax+0x1]
  595b93:	mov    QWORD PTR [r9+rdi*8],r8
  595b97:	cmp    rax,0x18
  595b9b:	jae    595bcb 
  595b9d:	lea    rdi,[rdi+rdi*2]
  595ba1:	shl    rdi,0x6
  595ba5:	add    rcx,rdi
  595ba8:	mov    DWORD PTR [rcx+rax*8],esi
  595bab:	mov    WORD PTR [rcx+rax*8+0x4],dx
  595bb0:	cmp    r8,0x18
  595bb4:	sete   al
  595bb7:	pop    rcx
  595bb8:	ret
  595bb9:	lea    rdx,[rip+0x1032a0]        # 698e60 
  595bc0:	mov    esi,0x40
  595bc5:	call   QWORD PTR [rip+0x10a205]        # 69fdd0 
  595bcb:	lea    rdx,[rip+0x1032a6]        # 698e78 
  595bd2:	mov    esi,0x18
  595bd7:	mov    rdi,rax
  595bda:	call   QWORD PTR [rip+0x10a1f0]        # 69fdd0 
