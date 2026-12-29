
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550d90 :
  550d90:	push   rbp
  550d91:	push   r15
  550d93:	push   r14
  550d95:	push   r13
  550d97:	push   r12
  550d99:	push   rbx
  550d9a:	sub    rsp,0x18
  550d9e:	mov    r10,rdx
  550da1:	xor    eax,eax
  550da3:	sub    rdx,rcx
  550da6:	cmovae rax,rdx
  550daa:	movabs rcx,0xaaaaaaaaaaaaaaab
  550db4:	mul    rcx
  550db7:	shr    rdx,0x2
  550dbb:	lea    rcx,[rdx+rdx*4]
  550dbf:	mov    rax,r10
  550dc2:	sub    rax,rcx
  550dc5:	cmp    rax,r10
  550dc8:	ja     550f64 
  550dce:	lea    r9,[rdx+rdx*1]
  550dd2:	cmp    r9,r10
  550dd5:	ja     550f83 
  550ddb:	lea    r11,[rdx+rdx*2]
  550ddf:	mov    QWORD PTR [rsp+0x10],r11
  550de4:	cmp    r11,r10
  550de7:	ja     550f79 
  550ded:	lea    r9,[rdx*4+0x0]
  550df5:	cmp    r9,r10
  550df8:	ja     550f83 
  550dfe:	cmp    rcx,r10
  550e01:	ja     550f80 
  550e07:	test   rax,rax
  550e0a:	je     550ef3 
  550e10:	mov    QWORD PTR [rsp+0x8],r8
  550e15:	mov    r9,QWORD PTR [rdi+0x210]
  550e1c:	mov    eax,DWORD PTR [rdi+0x218]
  550e22:	sub    r9,rax
  550e25:	shl    r9,0x2
  550e29:	add    r9,QWORD PTR [rdi+0x208]
  550e30:	xor    eax,eax
  550e32:	xor    ebx,ebx
  550e34:	xor    ebp,ebp
  550e36:	xor    r13d,r13d
  550e39:	xor    r12d,r12d
  550e3c:	xor    r15d,r15d
  550e3f:	xor    r14d,r14d
  550e42:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  550e50:	movzx  r11d,BYTE PTR [rsi]
  550e54:	movzx  r11d,WORD PTR [rdi+r11*2]
  550e59:	add    r11,r9
  550e5c:	mov    ebx,DWORD PTR [r11+rbx*4]
  550e60:	movzx  r11d,BYTE PTR [rsi+rdx*1]
  550e65:	movzx  r11d,WORD PTR [rdi+r11*2]
  550e6a:	add    r11,r9
  550e6d:	mov    ebp,DWORD PTR [r11+rbp*4]
  550e71:	movzx  r11d,BYTE PTR [rsi+rdx*2]
  550e76:	movzx  r11d,WORD PTR [rdi+r11*2]
  550e7b:	add    r11,r9
  550e7e:	mov    r8d,DWORD PTR [r11+r13*4]
  550e82:	lea    r11,[rdx+rdx*2]
  550e86:	movzx  r11d,BYTE PTR [rsi+r11*1]
  550e8b:	movzx  r11d,WORD PTR [rdi+r11*2]
  550e90:	add    r11,r9
  550e93:	mov    r12d,DWORD PTR [r11+r12*4]
  550e97:	movzx  r11d,BYTE PTR [rsi+rdx*4]
  550e9c:	movzx  r11d,WORD PTR [rdi+r11*2]
  550ea1:	add    r11,r9
  550ea4:	mov    r15d,DWORD PTR [r11+r15*4]
  550ea8:	mov    r11d,ebp
  550eab:	or     r11d,ebx
  550eae:	mov    r13d,r8d
  550eb1:	or     r13d,r12d
  550eb4:	or     r13d,r11d
  550eb7:	or     r13d,r15d
  550eba:	movzx  r11d,BYTE PTR [rsi+rcx*1]
  550ebf:	movzx  r11d,WORD PTR [rdi+r11*2]
  550ec4:	add    r11,r9
  550ec7:	mov    r14d,DWORD PTR [r11+r14*4]
  550ecb:	or     r13d,r14d
  550ece:	js     550ef7 
  550ed0:	movsxd rbx,ebx
  550ed3:	movsxd rbp,ebp
  550ed6:	movsxd r13,r8d
  550ed9:	movsxd r12,r12d
  550edc:	movsxd r15,r15d
  550edf:	movsxd r14,r14d
  550ee2:	inc    rsi
  550ee5:	dec    r10
  550ee8:	cmp    rcx,r10
  550eeb:	jne    550e50 
  550ef1:	jmp    550ef5 
  550ef3:	xor    eax,eax
  550ef5:	jmp    550f55 
  550ef7:	test   ebx,ebx
  550ef9:	js     550f25 
  550efb:	mov    ebx,ebp
  550efd:	test   ebp,ebp
  550eff:	js     550f25 
  550f01:	mov    ebx,r8d
  550f04:	test   r8d,r8d
  550f07:	js     550f25 
  550f09:	mov    ebx,r12d
  550f0c:	test   r12d,r12d
  550f0f:	js     550f25 
  550f11:	mov    ebx,r15d
  550f14:	test   r15d,r15d
  550f17:	js     550f25 
  550f19:	mov    ebx,r14d
  550f1c:	test   r14d,r14d
  550f1f:	jns    550fa6 
  550f25:	neg    ebx
  550f27:	mov    rax,QWORD PTR [rsp+0x8]
  550f2c:	mov    edi,DWORD PTR [rax+0x220]
  550f32:	imul   rdi,rbx
  550f36:	shr    rdi,0x20
  550f3a:	mov    rsi,QWORD PTR [rax+0x248]
  550f41:	cmp    rdi,rsi
  550f44:	jae    550f99 
  550f46:	mov    rax,QWORD PTR [rax+0x240]
  550f4d:	mov    edx,DWORD PTR [rax+rdi*8]
  550f50:	mov    eax,0x1
  550f55:	add    rsp,0x18
  550f59:	pop    rbx
  550f5a:	pop    r12
  550f5c:	pop    r13
  550f5e:	pop    r14
  550f60:	pop    r15
  550f62:	pop    rbp
  550f63:	ret
  550f64:	lea    rcx,[rip+0x147f05]        # 698e70 
  550f6b:	xor    edi,edi
  550f6d:	mov    rsi,rax
  550f70:	mov    rdx,r10
  550f73:	call   QWORD PTR [rip+0x14ed07]        # 69fc80 
  550f79:	mov    r9,QWORD PTR [rsp+0x10]
  550f7e:	jmp    550f83 
  550f80:	mov    r9,rcx
  550f83:	lea    rcx,[rip+0x147efe]        # 698e88 
  550f8a:	mov    rdi,r9
  550f8d:	mov    rsi,r10
  550f90:	mov    rdx,r10
  550f93:	call   QWORD PTR [rip+0x14ece7]        # 69fc80 
  550f99:	lea    rdx,[rip+0x14a2a8]        # 69b248 
  550fa0:	call   QWORD PTR [rip+0x14eca2]        # 69fc48 
  550fa6:	lea    rdi,[rip+0x148a63]        # 699a10 
  550fad:	call   QWORD PTR [rip+0x14ee0d]        # 69fdc0 
