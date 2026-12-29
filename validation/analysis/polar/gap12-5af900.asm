
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000005af900 :
  5af900:	push   rax
  5af901:	mov    rax,rdi
  5af904:	mov    rcx,QWORD PTR [rdi+0x10]
  5af908:	mov    rdi,QWORD PTR [rcx]
  5af90b:	cmp    rdi,0x3f
  5af90f:	ja     5af949 
  5af911:	mov    rax,QWORD PTR [rax]
  5af914:	mov    rcx,QWORD PTR [rax+0x8]
  5af918:	mov    r9,QWORD PTR [rax]
  5af91b:	mov    rax,QWORD PTR [r9+rdi*8]
  5af91f:	lea    r8,[rax+0x1]
  5af923:	mov    QWORD PTR [r9+rdi*8],r8
  5af927:	cmp    rax,0x18
  5af92b:	jae    5af95b 
  5af92d:	lea    rdi,[rdi+rdi*2]
  5af931:	shl    rdi,0x6
  5af935:	add    rcx,rdi
  5af938:	mov    DWORD PTR [rcx+rax*8],esi
  5af93b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  5af940:	cmp    r8,0x18
  5af944:	sete   al
  5af947:	pop    rcx
  5af948:	ret
  5af949:	lea    rdx,[rip+0xe9510]        # 698e60 
  5af950:	mov    esi,0x40
  5af955:	call   QWORD PTR [rip+0xf0475]        # 69fdd0 
  5af95b:	lea    rdx,[rip+0xe9516]        # 698e78 
  5af962:	mov    esi,0x18
  5af967:	mov    rdi,rax
  5af96a:	call   QWORD PTR [rip+0xf0460]        # 69fdd0 
