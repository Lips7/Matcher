
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550b20 :
  550b20:	push   rbp
  550b21:	push   r15
  550b23:	push   r14
  550b25:	push   r13
  550b27:	push   r12
  550b29:	push   rbx
  550b2a:	sub    rsp,0x28
  550b2e:	mov    QWORD PTR [rsp+0x10],rdx
  550b33:	xor    eax,eax
  550b35:	mov    rdx,rcx
  550b38:	sub    rdx,r8
  550b3b:	cmovae rax,rdx
  550b3f:	movabs rdx,0xaaaaaaaaaaaaaaab
  550b49:	mul    rdx
  550b4c:	shr    rdx,0x2
  550b50:	lea    rbx,[rdx+rdx*4]
  550b54:	mov    r8,rcx
  550b57:	sub    r8,rbx
  550b5a:	cmp    r8,rcx
  550b5d:	ja     550d47 
  550b63:	lea    r10,[rdx+rdx*1]
  550b67:	cmp    r10,rcx
  550b6a:	ja     550d6d 
  550b70:	lea    rax,[rdx+rdx*2]
  550b74:	mov    QWORD PTR [rsp],rax
  550b78:	cmp    rax,rcx
  550b7b:	ja     550d5f 
  550b81:	lea    r15,[rdx*4+0x0]
  550b89:	cmp    r15,rcx
  550b8c:	ja     550d65 
  550b92:	cmp    rbx,rcx
  550b95:	ja     550d6a 
  550b9b:	test   r8,r8
  550b9e:	je     550cae 
  550ba4:	mov    QWORD PTR [rsp+0x18],r9
  550ba9:	mov    QWORD PTR [rsp+0x8],rdi
  550bae:	mov    rax,QWORD PTR [rsp+0x10]
  550bb3:	add    r15,rax
  550bb6:	add    QWORD PTR [rsp],rax
  550bba:	add    r10,rax
  550bbd:	mov    QWORD PTR [rsp+0x20],r10
  550bc2:	add    rdx,rax
  550bc5:	add    rbx,rax
  550bc8:	mov    r13,QWORD PTR [rsi+0x210]
  550bcf:	mov    eax,DWORD PTR [rsi+0x218]
  550bd5:	sub    r13,rax
  550bd8:	shl    r13,0x2
  550bdc:	add    r13,QWORD PTR [rsi+0x208]
  550be3:	xor    ebp,ebp
  550be5:	xor    ecx,ecx
  550be7:	xor    r9d,r9d
  550bea:	xor    edi,edi
  550bec:	xor    r12d,r12d
  550bef:	xor    r14d,r14d
  550bf2:	xor    r11d,r11d
  550bf5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  550c00:	mov    rax,QWORD PTR [rsp+0x10]
  550c05:	movzx  r10d,BYTE PTR [rax+r11*1]
  550c0a:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c0f:	add    r10,r13
  550c12:	mov    ebp,DWORD PTR [r10+rbp*4]
  550c16:	movzx  r10d,BYTE PTR [rdx+r11*1]
  550c1b:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c20:	add    r10,r13
  550c23:	mov    ecx,DWORD PTR [r10+rcx*4]
  550c27:	mov    rax,QWORD PTR [rsp+0x20]
  550c2c:	movzx  r10d,BYTE PTR [rax+r11*1]
  550c31:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c36:	add    r10,r13
  550c39:	mov    eax,DWORD PTR [r10+r9*4]
  550c3d:	mov    r9,QWORD PTR [rsp]
  550c41:	movzx  r10d,BYTE PTR [r9+r11*1]
  550c46:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c4b:	add    r10,r13
  550c4e:	mov    edi,DWORD PTR [r10+rdi*4]
  550c52:	movzx  r10d,BYTE PTR [r15+r11*1]
  550c57:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c5c:	add    r10,r13
  550c5f:	mov    r12d,DWORD PTR [r10+r12*4]
  550c63:	mov    r10d,ecx
  550c66:	or     r10d,ebp
  550c69:	mov    r9d,eax
  550c6c:	or     r9d,edi
  550c6f:	or     r9d,r10d
  550c72:	movzx  r10d,BYTE PTR [rbx+r11*1]
  550c77:	movzx  r10d,WORD PTR [rsi+r10*2]
  550c7c:	add    r10,r13
  550c7f:	mov    r10d,DWORD PTR [r10+r14*4]
  550c83:	or     r9d,r12d
  550c86:	or     r9d,r10d
  550c89:	js     550cb5 
  550c8b:	inc    r11
  550c8e:	movsxd rbp,ebp
  550c91:	movsxd rcx,ecx
  550c94:	movsxd r9,eax
  550c97:	movsxd rdi,edi
  550c9a:	movsxd r12,r12d
  550c9d:	movsxd r14,r10d
  550ca0:	cmp    r8,r11
  550ca3:	jne    550c00 
  550ca9:	mov    rdi,QWORD PTR [rsp+0x8]
  550cae:	xor    eax,eax
  550cb0:	jmp    550d35 
  550cb5:	test   ebp,ebp
  550cb7:	js     550ce1 
  550cb9:	test   ecx,ecx
  550cbb:	js     550ce8 
  550cbd:	test   eax,eax
  550cbf:	js     550cf2 
  550cc1:	test   edi,edi
  550cc3:	js     550cfc 
  550cc5:	test   r12d,r12d
  550cc8:	js     550d06 
  550cca:	mov    edx,0x5
  550ccf:	test   r10d,r10d
  550cd2:	js     550d0e 
  550cd4:	lea    rdi,[rip+0x148045]        # 698d20 
  550cdb:	call   QWORD PTR [rip+0x14f0df]        # 69fdc0 
  550ce1:	xor    edx,edx
  550ce3:	mov    r10d,ebp
  550ce6:	jmp    550d0e 
  550ce8:	mov    edx,0x1
  550ced:	mov    r10d,ecx
  550cf0:	jmp    550d0e 
  550cf2:	mov    edx,0x2
  550cf7:	mov    r10d,eax
  550cfa:	jmp    550d0e 
  550cfc:	mov    edx,0x3
  550d01:	mov    r10d,edi
  550d04:	jmp    550d0e 
  550d06:	mov    edx,0x4
  550d0b:	mov    r10d,r12d
  550d0e:	imul   rdx,QWORD PTR [rsp+0x60]
  550d14:	mov    rax,QWORD PTR [rsp+0x18]
  550d19:	add    rax,rdx
  550d1c:	lea    rcx,[r11+rax*1]
  550d20:	inc    rcx
  550d23:	mov    rdi,QWORD PTR [rsp+0x8]
  550d28:	mov    DWORD PTR [rdi+0x8],r10d
  550d2c:	mov    QWORD PTR [rdi+0x10],rcx
  550d30:	mov    eax,0x1
  550d35:	mov    QWORD PTR [rdi],rax
  550d38:	add    rsp,0x28
  550d3c:	pop    rbx
  550d3d:	pop    r12
  550d3f:	pop    r13
  550d41:	pop    r14
  550d43:	pop    r15
  550d45:	pop    rbp
  550d46:	ret
  550d47:	lea    rax,[rip+0x148122]        # 698e70 
  550d4e:	xor    edi,edi
  550d50:	mov    rsi,r8
  550d53:	mov    rdx,rcx
  550d56:	mov    rcx,rax
  550d59:	call   QWORD PTR [rip+0x14ef21]        # 69fc80 
  550d5f:	mov    r10,QWORD PTR [rsp]
  550d63:	jmp    550d6d 
  550d65:	mov    r10,r15
  550d68:	jmp    550d6d 
  550d6a:	mov    r10,rbx
  550d6d:	lea    r8,[rip+0x148114]        # 698e88 
  550d74:	mov    rdi,r10
  550d77:	mov    rsi,rcx
  550d7a:	mov    rdx,rcx
  550d7d:	mov    rcx,r8
  550d80:	call   QWORD PTR [rip+0x14eefa]        # 69fc80 
