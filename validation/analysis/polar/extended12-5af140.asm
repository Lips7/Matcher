
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

00000000005af140 :
  5af140:	push   rax
  5af141:	mov    rax,rdi
  5af144:	mov    rcx,QWORD PTR [rdi+0x10]
  5af148:	mov    rdi,QWORD PTR [rcx]
  5af14b:	cmp    rdi,0x3f
  5af14f:	ja     5af189 
  5af151:	mov    rax,QWORD PTR [rax]
  5af154:	mov    rcx,QWORD PTR [rax+0x8]
  5af158:	mov    r9,QWORD PTR [rax]
  5af15b:	mov    rax,QWORD PTR [r9+rdi*8]
  5af15f:	lea    r8,[rax+0x1]
  5af163:	mov    QWORD PTR [r9+rdi*8],r8
  5af167:	cmp    rax,0x18
  5af16b:	jae    5af19b 
  5af16d:	lea    rdi,[rdi+rdi*2]
  5af171:	shl    rdi,0x6
  5af175:	add    rcx,rdi
  5af178:	mov    DWORD PTR [rcx+rax*8],esi
  5af17b:	mov    WORD PTR [rcx+rax*8+0x4],dx
  5af180:	cmp    r8,0x18
  5af184:	sete   al
  5af187:	pop    rcx
  5af188:	ret
  5af189:	lea    rdx,[rip+0xe9b18]        # 698ca8 
  5af190:	mov    esi,0x40
  5af195:	call   QWORD PTR [rip+0xf0aad]        # 69fc48 
  5af19b:	lea    rdx,[rip+0xe9b1e]        # 698cc0 
  5af1a2:	mov    esi,0x18
  5af1a7:	mov    rdi,rax
  5af1aa:	call   QWORD PTR [rip+0xf0a98]        # 69fc48 
