
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550cd0 :
  550cd0:	push   rbp
  550cd1:	push   r15
  550cd3:	push   r14
  550cd5:	push   r13
  550cd7:	push   r12
  550cd9:	push   rbx
  550cda:	sub    rsp,0x18
  550cde:	mov    r10,rdx
  550ce1:	xor    eax,eax
  550ce3:	sub    rdx,rcx
  550ce6:	cmovae rax,rdx
  550cea:	movabs rcx,0xaaaaaaaaaaaaaaab
  550cf4:	mul    rcx
  550cf7:	shr    rdx,0x2
  550cfb:	lea    rcx,[rdx+rdx*4]
  550cff:	mov    r9,r10
  550d02:	sub    r9,rcx
  550d05:	cmp    r9,r10
  550d08:	ja     550ea2 
  550d0e:	lea    rax,[rdx+rdx*1]
  550d12:	cmp    rax,r10
  550d15:	ja     550ec1 
  550d1b:	lea    r11,[rdx+rdx*2]
  550d1f:	mov    QWORD PTR [rsp+0x10],r11
  550d24:	cmp    r11,r10
  550d27:	ja     550eb7 
  550d2d:	lea    rax,[rdx*4+0x0]
  550d35:	cmp    rax,r10
  550d38:	ja     550ec1 
  550d3e:	cmp    rcx,r10
  550d41:	ja     550ebe 
  550d47:	xor    eax,eax
  550d49:	test   r9,r9
  550d4c:	je     550e31 
  550d52:	mov    QWORD PTR [rsp+0x8],r8
  550d57:	mov    r15,QWORD PTR [rdi+0x210]
  550d5e:	mov    r9d,DWORD PTR [rdi+0x218]
  550d65:	sub    r15,r9
  550d68:	shl    r15,0x2
  550d6c:	add    r15,QWORD PTR [rdi+0x208]
  550d73:	xor    r9d,r9d
  550d76:	xor    r13d,r13d
  550d79:	xor    r8d,r8d
  550d7c:	xor    r14d,r14d
  550d7f:	xor    ebp,ebp
  550d81:	xor    ebx,ebx
  550d83:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  550d90:	movzx  r11d,BYTE PTR [rsi]
  550d94:	movzx  r11d,WORD PTR [rdi+r11*2]
  550d99:	movsxd r9,r9d
  550d9c:	add    r11,r15
  550d9f:	mov    r9d,DWORD PTR [r11+r9*4]
  550da3:	movzx  r11d,BYTE PTR [rsi+rdx*1]
  550da8:	movzx  r11d,WORD PTR [rdi+r11*2]
  550dad:	movsxd r13,r13d
  550db0:	add    r11,r15
  550db3:	mov    r13d,DWORD PTR [r11+r13*4]
  550db7:	movzx  r11d,BYTE PTR [rsi+rdx*2]
  550dbc:	movzx  r11d,WORD PTR [rdi+r11*2]
  550dc1:	movsxd r12,r8d
  550dc4:	add    r11,r15
  550dc7:	mov    r8d,DWORD PTR [r11+r12*4]
  550dcb:	lea    r11,[rdx+rdx*2]
  550dcf:	movzx  r11d,BYTE PTR [rsi+r11*1]
  550dd4:	movzx  r11d,WORD PTR [rdi+r11*2]
  550dd9:	movsxd r14,r14d
  550ddc:	add    r11,r15
  550ddf:	mov    r14d,DWORD PTR [r11+r14*4]
  550de3:	movzx  r11d,BYTE PTR [rsi+rdx*4]
  550de8:	movzx  r11d,WORD PTR [rdi+r11*2]
  550ded:	movsxd rbp,ebp
  550df0:	add    r11,r15
  550df3:	mov    ebp,DWORD PTR [r11+rbp*4]
  550df7:	mov    r11d,r13d
  550dfa:	or     r11d,r9d
  550dfd:	mov    r12d,r8d
  550e00:	or     r12d,r14d
  550e03:	or     r12d,r11d
  550e06:	or     r12d,ebp
  550e09:	movzx  r11d,BYTE PTR [rsi+rcx*1]
  550e0e:	movzx  r11d,WORD PTR [rdi+r11*2]
  550e13:	movsxd rbx,ebx
  550e16:	add    r11,r15
  550e19:	mov    ebx,DWORD PTR [r11+rbx*4]
  550e1d:	or     r12d,ebx
  550e20:	js     550e33 
  550e22:	inc    rsi
  550e25:	dec    r10
  550e28:	cmp    rcx,r10
  550e2b:	jne    550d90 
  550e31:	jmp    550e93 
  550e33:	test   r9d,r9d
  550e36:	js     550e62 
  550e38:	mov    r9d,r13d
  550e3b:	test   r13d,r13d
  550e3e:	js     550e62 
  550e40:	mov    r9d,r8d
  550e43:	test   r8d,r8d
  550e46:	js     550e62 
  550e48:	mov    r9d,r14d
  550e4b:	test   r14d,r14d
  550e4e:	js     550e62 
  550e50:	mov    r9d,ebp
  550e53:	test   ebp,ebp
  550e55:	js     550e62 
  550e57:	mov    r9d,ebx
  550e5a:	test   ebx,ebx
  550e5c:	jns    550ee4 
  550e62:	neg    r9d
  550e65:	mov    rax,QWORD PTR [rsp+0x8]
  550e6a:	mov    edi,DWORD PTR [rax+0x220]
  550e70:	imul   rdi,r9
  550e74:	shr    rdi,0x20
  550e78:	mov    rsi,QWORD PTR [rax+0x248]
  550e7f:	cmp    rdi,rsi
  550e82:	jae    550ed7 
  550e84:	mov    rax,QWORD PTR [rax+0x240]
  550e8b:	mov    edx,DWORD PTR [rax+rdi*8]
  550e8e:	mov    eax,0x1
  550e93:	add    rsp,0x18
  550e97:	pop    rbx
  550e98:	pop    r12
  550e9a:	pop    r13
  550e9c:	pop    r14
  550e9e:	pop    r15
  550ea0:	pop    rbp
  550ea1:	ret
  550ea2:	lea    rcx,[rip+0x147f87]        # 698e30 
  550ea9:	xor    edi,edi
  550eab:	mov    rsi,r9
  550eae:	mov    rdx,r10
  550eb1:	call   QWORD PTR [rip+0x14ed89]        # 69fc40 
  550eb7:	mov    rax,QWORD PTR [rsp+0x10]
  550ebc:	jmp    550ec1 
  550ebe:	mov    rax,rcx
  550ec1:	lea    rcx,[rip+0x147f80]        # 698e48 
  550ec8:	mov    rdi,rax
  550ecb:	mov    rsi,r10
  550ece:	mov    rdx,r10
  550ed1:	call   QWORD PTR [rip+0x14ed69]        # 69fc40 
  550ed7:	lea    rdx,[rip+0x14a32a]        # 69b208 
  550ede:	call   QWORD PTR [rip+0x14ed24]        # 69fc08 
  550ee4:	lea    rdi,[rip+0x148ae5]        # 6999d0 
  550eeb:	call   QWORD PTR [rip+0x14ee8f]        # 69fd80 
