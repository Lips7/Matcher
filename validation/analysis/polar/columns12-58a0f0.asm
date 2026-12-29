
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

000000000058a0f0 :
  58a0f0:	push   rax
  58a0f1:	mov    rax,rdi
  58a0f4:	mov    rcx,QWORD PTR [rdi+0x10]
  58a0f8:	mov    rdi,QWORD PTR [rcx]
  58a0fb:	cmp    rdi,0x3f
  58a0ff:	ja     58a139 
  58a101:	mov    rax,QWORD PTR [rax]
  58a104:	mov    rcx,QWORD PTR [rax+0x8]
  58a108:	mov    r9,QWORD PTR [rax]
  58a10b:	mov    rax,QWORD PTR [r9+rdi*8]
  58a10f:	lea    r8,[rax+0x1]
  58a113:	mov    QWORD PTR [r9+rdi*8],r8
  58a117:	cmp    rax,0x18
  58a11b:	jae    58a14b 
  58a11d:	lea    rdi,[rdi+rdi*2]
  58a121:	shl    rdi,0x6
  58a125:	add    rcx,rdi
  58a128:	mov    DWORD PTR [rcx+rax*8],esi
  58a12b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  58a130:	cmp    r8,0x18
  58a134:	sete   al
  58a137:	pop    rcx
  58a138:	ret
  58a139:	lea    rdx,[rip+0xff790]        # 6898d0 
  58a140:	mov    esi,0x40
  58a145:	call   QWORD PTR [rip+0x1066f5]        # 690840 
  58a14b:	lea    rdx,[rip+0xff796]        # 6898e8 
  58a152:	mov    esi,0x18
  58a157:	mov    rdi,rax
  58a15a:	call   QWORD PTR [rip+0x1066e0]        # 690840 
