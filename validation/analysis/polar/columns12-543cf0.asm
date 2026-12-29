
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

0000000000543cf0 :
  543cf0:	push   rbp
  543cf1:	push   r15
  543cf3:	push   r14
  543cf5:	push   r13
  543cf7:	push   r12
  543cf9:	push   rbx
  543cfa:	sub    rsp,0x18
  543cfe:	mov    r10,rdx
  543d01:	xor    eax,eax
  543d03:	sub    rdx,rcx
  543d06:	cmovae rax,rdx
  543d0a:	movabs rcx,0xaaaaaaaaaaaaaaab
  543d14:	mul    rcx
  543d17:	shr    rdx,0x2
  543d1b:	lea    rcx,[rdx+rdx*4]
  543d1f:	mov    r9,r10
  543d22:	sub    r9,rcx
  543d25:	cmp    r9,r10
  543d28:	ja     543ec9 
  543d2e:	lea    rax,[rdx+rdx*1]
  543d32:	cmp    rax,r10
  543d35:	ja     543ee8 
  543d3b:	lea    r11,[rdx+rdx*2]
  543d3f:	mov    QWORD PTR [rsp+0x10],r11
  543d44:	cmp    r11,r10
  543d47:	ja     543ede 
  543d4d:	lea    rax,[rdx*4+0x0]
  543d55:	cmp    rax,r10
  543d58:	ja     543ee8 
  543d5e:	cmp    rcx,r10
  543d61:	ja     543ee5 
  543d67:	xor    eax,eax
  543d69:	test   r9,r9
  543d6c:	je     543e47 
  543d72:	mov    QWORD PTR [rsp+0x8],r8
  543d77:	mov    r13d,DWORD PTR [rdi+0x218]
  543d7e:	mov    rbx,QWORD PTR [rdi+0x208]
  543d85:	xor    r11d,r11d
  543d88:	xor    r12d,r12d
  543d8b:	xor    r15d,r15d
  543d8e:	xor    r14d,r14d
  543d91:	xor    ebp,ebp
  543d93:	xor    r9d,r9d
  543d96:	cs nop WORD PTR [rax+rax*1+0x0]
  543da0:	movzx  r8d,BYTE PTR [rsi]
  543da4:	movzx  r8d,WORD PTR [rdi+r8*2]
  543da9:	mov    r11d,r11d
  543dac:	add    r8,rbx
  543daf:	mov    r11d,DWORD PTR [r8+r11*4]
  543db3:	movzx  r8d,BYTE PTR [rsi+rdx*1]
  543db8:	movzx  r8d,WORD PTR [rdi+r8*2]
  543dbd:	mov    r12d,r12d
  543dc0:	add    r8,rbx
  543dc3:	mov    r12d,DWORD PTR [r8+r12*4]
  543dc7:	movzx  r8d,BYTE PTR [rsi+rdx*2]
  543dcc:	movzx  r8d,WORD PTR [rdi+r8*2]
  543dd1:	mov    r15d,r15d
  543dd4:	add    r8,rbx
  543dd7:	mov    r15d,DWORD PTR [r8+r15*4]
  543ddb:	lea    r8,[rdx+rdx*2]
  543ddf:	movzx  r8d,BYTE PTR [rsi+r8*1]
  543de4:	movzx  r8d,WORD PTR [rdi+r8*2]
  543de9:	mov    r14d,r14d
  543dec:	add    r8,rbx
  543def:	mov    r14d,DWORD PTR [r8+r14*4]
  543df3:	movzx  r8d,BYTE PTR [rsi+rdx*4]
  543df8:	movzx  r8d,WORD PTR [rdi+r8*2]
  543dfd:	mov    ebp,ebp
  543dff:	add    r8,rbx
  543e02:	mov    ebp,DWORD PTR [r8+rbp*4]
  543e06:	movzx  r8d,BYTE PTR [rsi+rcx*1]
  543e0b:	movzx  r8d,WORD PTR [rdi+r8*2]
  543e10:	add    r8,rbx
  543e13:	mov    r9d,r9d
  543e16:	mov    r9d,DWORD PTR [r8+r9*4]
  543e1a:	cmp    r11d,r13d
  543e1d:	jae    543e49 
  543e1f:	cmp    r12d,r13d
  543e22:	jae    543e49 
  543e24:	cmp    r15d,r13d
  543e27:	jae    543e49 
  543e29:	cmp    r14d,r13d
  543e2c:	jae    543e49 
  543e2e:	cmp    ebp,r13d
  543e31:	jae    543e49 
  543e33:	cmp    r9d,r13d
  543e36:	jae    543e49 
  543e38:	inc    rsi
  543e3b:	dec    r10
  543e3e:	cmp    rcx,r10
  543e41:	jne    543da0 
  543e47:	jmp    543eba 
  543e49:	mov    rdx,QWORD PTR [rsp+0x8]
  543e4e:	mov    eax,DWORD PTR [rdx+0x218]
  543e54:	cmp    r11d,eax
  543e57:	jae    543e84 
  543e59:	mov    r11d,r12d
  543e5c:	cmp    r12d,eax
  543e5f:	jae    543e84 
  543e61:	mov    r11d,r15d
  543e64:	cmp    r15d,eax
  543e67:	jae    543e84 
  543e69:	mov    r11d,r14d
  543e6c:	cmp    r14d,eax
  543e6f:	jae    543e84 
  543e71:	mov    r11d,ebp
  543e74:	cmp    ebp,eax
  543e76:	jae    543e84 
  543e78:	mov    r11d,r9d
  543e7b:	cmp    r9d,eax
  543e7e:	jb     543f0b 
  543e84:	mov    rax,QWORD PTR [rdx+0x210]
  543e8b:	mov    ecx,r11d
  543e8e:	sub    rax,rcx
  543e91:	mov    edi,DWORD PTR [rdx+0x220]
  543e97:	imul   rdi,rax
  543e9b:	shr    rdi,0x20
  543e9f:	mov    rsi,QWORD PTR [rdx+0x248]
  543ea6:	cmp    rdi,rsi
  543ea9:	jae    543efe 
  543eab:	mov    rax,QWORD PTR [rdx+0x240]
  543eb2:	mov    edx,DWORD PTR [rax+rdi*8]
  543eb5:	mov    eax,0x1
  543eba:	add    rsp,0x18
  543ebe:	pop    rbx
  543ebf:	pop    r12
  543ec1:	pop    r13
  543ec3:	pop    r14
  543ec5:	pop    r15
  543ec7:	pop    rbp
  543ec8:	ret
  543ec9:	lea    rcx,[rip+0x145bc8]        # 689a98 
  543ed0:	xor    edi,edi
  543ed2:	mov    rsi,r9
  543ed5:	mov    rdx,r10
  543ed8:	call   QWORD PTR [rip+0x14c99a]        # 690878 
  543ede:	mov    rax,QWORD PTR [rsp+0x10]
  543ee3:	jmp    543ee8 
  543ee5:	mov    rax,rcx
  543ee8:	lea    rcx,[rip+0x145bc1]        # 689ab0 
  543eef:	mov    rdi,rax
  543ef2:	mov    rsi,r10
  543ef5:	mov    rdx,r10
  543ef8:	call   QWORD PTR [rip+0x14c97a]        # 690878 
  543efe:	lea    rdx,[rip+0x145983]        # 689888 
  543f05:	call   QWORD PTR [rip+0x14c935]        # 690840 
  543f0b:	lea    rdi,[rip+0x146756]        # 68a668 
  543f12:	call   QWORD PTR [rip+0x14caa0]        # 6909b8 
