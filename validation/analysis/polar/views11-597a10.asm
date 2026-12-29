
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

0000000000597a10 :
  597a10:	push   rax
  597a11:	mov    rax,rdi
  597a14:	mov    rcx,QWORD PTR [rdi+0x10]
  597a18:	mov    rdi,QWORD PTR [rcx]
  597a1b:	cmp    rdi,0x3f
  597a1f:	ja     597a59 
  597a21:	mov    rax,QWORD PTR [rax]
  597a24:	mov    rcx,QWORD PTR [rax+0x8]
  597a28:	mov    r9,QWORD PTR [rax]
  597a2b:	mov    rax,QWORD PTR [r9+rdi*8]
  597a2f:	lea    r8,[rax+0x1]
  597a33:	mov    QWORD PTR [r9+rdi*8],r8
  597a37:	cmp    rax,0x18
  597a3b:	jae    597a6b 
  597a3d:	lea    rdi,[rdi+rdi*2]
  597a41:	shl    rdi,0x6
  597a45:	add    rcx,rdi
  597a48:	mov    DWORD PTR [rcx+rax*8],esi
  597a4b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  597a50:	cmp    r8,0x18
  597a54:	sete   al
  597a57:	pop    rcx
  597a58:	ret
  597a59:	lea    rdx,[rip+0x101d90]        # 6997f0 
  597a60:	mov    esi,0x40
  597a65:	call   QWORD PTR [rip+0x108cc5]        # 6a0730 
  597a6b:	lea    rdx,[rip+0x101d96]        # 699808 
  597a72:	mov    esi,0x18
  597a77:	mov    rdi,rax
  597a7a:	call   QWORD PTR [rip+0x108cb0]        # 6a0730 
