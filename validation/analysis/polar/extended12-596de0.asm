
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

0000000000596de0 :
  596de0:	push   rax
  596de1:	mov    rax,rdi
  596de4:	mov    rcx,QWORD PTR [rdi+0x10]
  596de8:	mov    rdi,QWORD PTR [rcx]
  596deb:	cmp    rdi,0x3f
  596def:	ja     596e29 
  596df1:	mov    rax,QWORD PTR [rax]
  596df4:	mov    rcx,QWORD PTR [rax+0x8]
  596df8:	mov    r9,QWORD PTR [rax]
  596dfb:	mov    rax,QWORD PTR [r9+rdi*8]
  596dff:	lea    r8,[rax+0x1]
  596e03:	mov    QWORD PTR [r9+rdi*8],r8
  596e07:	cmp    rax,0x18
  596e0b:	jae    596e3b 
  596e0d:	lea    rdi,[rdi+rdi*2]
  596e11:	shl    rdi,0x6
  596e15:	add    rcx,rdi
  596e18:	mov    DWORD PTR [rcx+rax*8],esi
  596e1b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  596e20:	cmp    r8,0x18
  596e24:	sete   al
  596e27:	pop    rcx
  596e28:	ret
  596e29:	lea    rdx,[rip+0x101e78]        # 698ca8 
  596e30:	mov    esi,0x40
  596e35:	call   QWORD PTR [rip+0x108e0d]        # 69fc48 
  596e3b:	lea    rdx,[rip+0x101e7e]        # 698cc0 
  596e42:	mov    esi,0x18
  596e47:	mov    rdi,rax
  596e4a:	call   QWORD PTR [rip+0x108df8]        # 69fc48 
