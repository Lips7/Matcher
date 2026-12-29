
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550a60 :
  550a60:	push   rbp
  550a61:	push   r15
  550a63:	push   r14
  550a65:	push   r13
  550a67:	push   r12
  550a69:	push   rbx
  550a6a:	sub    rsp,0x28
  550a6e:	mov    QWORD PTR [rsp+0x18],rdx
  550a73:	xor    eax,eax
  550a75:	mov    rdx,rcx
  550a78:	sub    rdx,r8
  550a7b:	cmovae rax,rdx
  550a7f:	movabs rdx,0xaaaaaaaaaaaaaaab
  550a89:	mul    rdx
  550a8c:	shr    rdx,0x2
  550a90:	lea    rax,[rdx+rdx*4]
  550a94:	mov    r8,rcx
  550a97:	mov    QWORD PTR [rsp+0x8],rax
  550a9c:	sub    r8,rax
  550a9f:	cmp    r8,rcx
  550aa2:	ja     550c8d 
  550aa8:	lea    r14,[rdx+rdx*1]
  550aac:	cmp    r14,rcx
  550aaf:	ja     550cb5 
  550ab5:	lea    rax,[rdx+rdx*2]
  550ab9:	mov    QWORD PTR [rsp],rax
  550abd:	cmp    rax,rcx
  550ac0:	ja     550ca5 
  550ac6:	lea    r12,[rdx*4+0x0]
  550ace:	cmp    r12,rcx
  550ad1:	ja     550cab 
  550ad7:	lea    rax,[rdx+rdx*4]
  550adb:	cmp    rax,rcx
  550ade:	ja     550cb0 
  550ae4:	xor    eax,eax
  550ae6:	test   r8,r8
  550ae9:	je     550c7b 
  550aef:	mov    QWORD PTR [rsp+0x20],r9
  550af4:	mov    QWORD PTR [rsp+0x10],rdi
  550af9:	mov    rcx,QWORD PTR [rsp+0x18]
  550afe:	add    r12,rcx
  550b01:	add    QWORD PTR [rsp],rcx
  550b05:	add    r14,rcx
  550b08:	add    rdx,rcx
  550b0b:	mov    r13,QWORD PTR [rsi+0x210]
  550b12:	mov    eax,DWORD PTR [rsi+0x218]
  550b18:	sub    r13,rax
  550b1b:	shl    r13,0x2
  550b1f:	add    r13,QWORD PTR [rsi+0x208]
  550b26:	add    QWORD PTR [rsp+0x8],rcx
  550b2b:	xor    edi,edi
  550b2d:	xor    r9d,r9d
  550b30:	xor    eax,eax
  550b32:	xor    ecx,ecx
  550b34:	xor    ebp,ebp
  550b36:	xor    r15d,r15d
  550b39:	xor    r11d,r11d
  550b3c:	nop    DWORD PTR [rax+0x0]
  550b40:	mov    r10,QWORD PTR [rsp+0x18]
  550b45:	movzx  r10d,BYTE PTR [r10+r11*1]
  550b4a:	movzx  r10d,WORD PTR [rsi+r10*2]
  550b4f:	movsxd rdi,edi
  550b52:	add    r10,r13
  550b55:	mov    edi,DWORD PTR [r10+rdi*4]
  550b59:	movzx  r10d,BYTE PTR [rdx+r11*1]
  550b5e:	movzx  r10d,WORD PTR [rsi+r10*2]
  550b63:	movsxd r9,r9d
  550b66:	add    r10,r13
  550b69:	mov    r9d,DWORD PTR [r10+r9*4]
  550b6d:	mov    rbx,r14
  550b70:	movzx  r10d,BYTE PTR [r14+r11*1]
  550b75:	movzx  r10d,WORD PTR [rsi+r10*2]
  550b7a:	movsxd r14,eax
  550b7d:	add    r10,r13
  550b80:	mov    eax,DWORD PTR [r10+r14*4]
  550b84:	mov    r10,QWORD PTR [rsp]
  550b88:	movzx  r10d,BYTE PTR [r10+r11*1]
  550b8d:	movzx  r10d,WORD PTR [rsi+r10*2]
  550b92:	movsxd rcx,ecx
  550b95:	add    r10,r13
  550b98:	mov    ecx,DWORD PTR [r10+rcx*4]
  550b9c:	movzx  r10d,BYTE PTR [r12+r11*1]
  550ba1:	movzx  r10d,WORD PTR [rsi+r10*2]
  550ba6:	movsxd rbp,ebp
  550ba9:	add    r10,r13
  550bac:	mov    ebp,DWORD PTR [r10+rbp*4]
  550bb0:	mov    r10d,r9d
  550bb3:	or     r10d,edi
  550bb6:	mov    r14d,eax
  550bb9:	or     r14d,ecx
  550bbc:	or     r14d,r10d
  550bbf:	mov    r10,QWORD PTR [rsp+0x8]
  550bc4:	movzx  r10d,BYTE PTR [r10+r11*1]
  550bc9:	movzx  r10d,WORD PTR [rsi+r10*2]
  550bce:	movsxd r15,r15d
  550bd1:	add    r10,r13
  550bd4:	mov    r15d,DWORD PTR [r10+r15*4]
  550bd8:	or     r14d,ebp
  550bdb:	or     r14d,r15d
  550bde:	js     550bfb 
  550be0:	inc    r11
  550be3:	cmp    r8,r11
  550be6:	mov    r14,rbx
  550be9:	jne    550b40 
  550bef:	mov    rdi,QWORD PTR [rsp+0x10]
  550bf4:	xor    eax,eax
  550bf6:	jmp    550c7b 
  550bfb:	test   edi,edi
  550bfd:	js     550c27 
  550bff:	test   r9d,r9d
  550c02:	js     550c2e 
  550c04:	test   eax,eax
  550c06:	js     550c38 
  550c08:	test   ecx,ecx
  550c0a:	js     550c42 
  550c0c:	test   ebp,ebp
  550c0e:	js     550c4c 
  550c10:	mov    edx,0x5
  550c15:	test   r15d,r15d
  550c18:	js     550c54 
  550c1a:	lea    rdi,[rip+0x1480bf]        # 698ce0 
  550c21:	call   QWORD PTR [rip+0x14f159]        # 69fd80 
  550c27:	xor    edx,edx
  550c29:	mov    r15d,edi
  550c2c:	jmp    550c54 
  550c2e:	mov    edx,0x1
  550c33:	mov    r15d,r9d
  550c36:	jmp    550c54 
  550c38:	mov    edx,0x2
  550c3d:	mov    r15d,eax
  550c40:	jmp    550c54 
  550c42:	mov    edx,0x3
  550c47:	mov    r15d,ecx
  550c4a:	jmp    550c54 
  550c4c:	mov    edx,0x4
  550c51:	mov    r15d,ebp
  550c54:	imul   rdx,QWORD PTR [rsp+0x60]
  550c5a:	mov    rax,QWORD PTR [rsp+0x20]
  550c5f:	add    rax,rdx
  550c62:	lea    rcx,[r11+rax*1]
  550c66:	inc    rcx
  550c69:	mov    rdi,QWORD PTR [rsp+0x10]
  550c6e:	mov    DWORD PTR [rdi+0x8],r15d
  550c72:	mov    QWORD PTR [rdi+0x10],rcx
  550c76:	mov    eax,0x1
  550c7b:	mov    QWORD PTR [rdi],rax
  550c7e:	add    rsp,0x28
  550c82:	pop    rbx
  550c83:	pop    r12
  550c85:	pop    r13
  550c87:	pop    r14
  550c89:	pop    r15
  550c8b:	pop    rbp
  550c8c:	ret
  550c8d:	lea    rax,[rip+0x14819c]        # 698e30 
  550c94:	xor    edi,edi
  550c96:	mov    rsi,r8
  550c99:	mov    rdx,rcx
  550c9c:	mov    rcx,rax
  550c9f:	call   QWORD PTR [rip+0x14ef9b]        # 69fc40 
  550ca5:	mov    r14,QWORD PTR [rsp]
  550ca9:	jmp    550cb5 
  550cab:	mov    r14,r12
  550cae:	jmp    550cb5 
  550cb0:	mov    r14,QWORD PTR [rsp+0x8]
  550cb5:	lea    r8,[rip+0x14818c]        # 698e48 
  550cbc:	mov    rdi,r14
  550cbf:	mov    rsi,rcx
  550cc2:	mov    rdx,rcx
  550cc5:	mov    rcx,r8
  550cc8:	call   QWORD PTR [rip+0x14ef72]        # 69fc40 
