
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

00000000005a0850 :
  5a0850:	push   rax
  5a0851:	mov    rax,rdi
  5a0854:	mov    rcx,QWORD PTR [rdi+0x10]
  5a0858:	mov    rdi,QWORD PTR [rcx]
  5a085b:	cmp    rdi,0x3f
  5a085f:	ja     5a0899 
  5a0861:	mov    rax,QWORD PTR [rax]
  5a0864:	mov    rcx,QWORD PTR [rax+0x8]
  5a0868:	mov    r9,QWORD PTR [rax]
  5a086b:	mov    rax,QWORD PTR [r9+rdi*8]
  5a086f:	lea    r8,[rax+0x1]
  5a0873:	mov    QWORD PTR [r9+rdi*8],r8
  5a0877:	cmp    rax,0x18
  5a087b:	jae    5a08ab 
  5a087d:	lea    rdi,[rdi+rdi*2]
  5a0881:	shl    rdi,0x6
  5a0885:	add    rcx,rdi
  5a0888:	mov    DWORD PTR [rcx+rax*8],esi
  5a088b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  5a0890:	cmp    r8,0x18
  5a0894:	sete   al
  5a0897:	pop    rcx
  5a0898:	ret
  5a0899:	lea    rdx,[rip+0xe9030]        # 6898d0 
  5a08a0:	mov    esi,0x40
  5a08a5:	call   QWORD PTR [rip+0xeff95]        # 690840 
  5a08ab:	lea    rdx,[rip+0xe9036]        # 6898e8 
  5a08b2:	mov    esi,0x18
  5a08b7:	mov    rdi,rax
  5a08ba:	call   QWORD PTR [rip+0xeff80]        # 690840 
