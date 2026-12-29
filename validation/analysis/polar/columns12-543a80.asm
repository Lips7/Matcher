
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

0000000000543a80 :
  543a80:	push   rbp
  543a81:	push   r15
  543a83:	push   r14
  543a85:	push   r13
  543a87:	push   r12
  543a89:	push   rbx
  543a8a:	sub    rsp,0x28
  543a8e:	mov    QWORD PTR [rsp+0x10],rdx
  543a93:	xor    eax,eax
  543a95:	mov    rdx,rcx
  543a98:	sub    rdx,r8
  543a9b:	cmovae rax,rdx
  543a9f:	movabs rdx,0xaaaaaaaaaaaaaaab
  543aa9:	mul    rdx
  543aac:	shr    rdx,0x2
  543ab0:	lea    r8,[rdx+rdx*4]
  543ab4:	mov    r10,rcx
  543ab7:	sub    r10,r8
  543aba:	cmp    r10,rcx
  543abd:	ja     543caa 
  543ac3:	lea    r11,[rdx+rdx*1]
  543ac7:	cmp    r11,rcx
  543aca:	ja     543cd0 
  543ad0:	lea    rax,[rdx+rdx*2]
  543ad4:	mov    QWORD PTR [rsp],rax
  543ad8:	cmp    rax,rcx
  543adb:	ja     543cc2 
  543ae1:	lea    r12,[rdx*4+0x0]
  543ae9:	cmp    r12,rcx
  543aec:	ja     543cc8 
  543af2:	mov    r13,r8
  543af5:	sub    r13,rcx
  543af8:	ja     543ccd 
  543afe:	xor    eax,eax
  543b00:	test   r10,r10
  543b03:	je     543c98 
  543b09:	mov    QWORD PTR [rsp+0x18],r9
  543b0e:	mov    QWORD PTR [rsp+0x8],rdi
  543b13:	mov    rax,QWORD PTR [rsp+0x10]
  543b18:	add    r12,rax
  543b1b:	add    QWORD PTR [rsp],rax
  543b1f:	add    r11,rax
  543b22:	mov    QWORD PTR [rsp+0x20],r11
  543b27:	add    rdx,rax
  543b2a:	add    r8,rax
  543b2d:	mov    eax,DWORD PTR [rsi+0x218]
  543b33:	mov    r11,QWORD PTR [rsi+0x208]
  543b3a:	mov    ecx,0x1
  543b3f:	xor    r9d,r9d
  543b42:	xor    edi,edi
  543b44:	xor    r15d,r15d
  543b47:	xor    r10d,r10d
  543b4a:	xor    ebp,ebp
  543b4c:	xor    ebx,ebx
  543b4e:	xchg   ax,ax
  543b50:	mov    r14,QWORD PTR [rsp+0x10]
  543b55:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  543b5b:	movzx  r14d,WORD PTR [rsi+r14*2]
  543b60:	mov    r9d,r9d
  543b63:	add    r14,r11
  543b66:	mov    r9d,DWORD PTR [r14+r9*4]
  543b6a:	movzx  r14d,BYTE PTR [rdx+rcx*1-0x1]
  543b70:	movzx  r14d,WORD PTR [rsi+r14*2]
  543b75:	mov    edi,edi
  543b77:	add    r14,r11
  543b7a:	mov    edi,DWORD PTR [r14+rdi*4]
  543b7e:	mov    r14,QWORD PTR [rsp+0x20]
  543b83:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  543b89:	movzx  r14d,WORD PTR [rsi+r14*2]
  543b8e:	mov    r15d,r15d
  543b91:	add    r14,r11
  543b94:	mov    r15d,DWORD PTR [r14+r15*4]
  543b98:	mov    r14,QWORD PTR [rsp]
  543b9c:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  543ba2:	movzx  r14d,WORD PTR [rsi+r14*2]
  543ba7:	mov    r10d,r10d
  543baa:	add    r14,r11
  543bad:	mov    r10d,DWORD PTR [r14+r10*4]
  543bb1:	movzx  r14d,BYTE PTR [r12+rcx*1-0x1]
  543bb7:	movzx  r14d,WORD PTR [rsi+r14*2]
  543bbc:	mov    ebp,ebp
  543bbe:	add    r14,r11
  543bc1:	mov    ebp,DWORD PTR [r14+rbp*4]
  543bc5:	movzx  r14d,BYTE PTR [r8+rcx*1-0x1]
  543bcb:	movzx  r14d,WORD PTR [rsi+r14*2]
  543bd0:	add    r14,r11
  543bd3:	mov    ebx,ebx
  543bd5:	mov    ebx,DWORD PTR [r14+rbx*4]
  543bd9:	cmp    r9d,eax
  543bdc:	jae    543c14 
  543bde:	cmp    edi,eax
  543be0:	jae    543c14 
  543be2:	cmp    r15d,eax
  543be5:	jae    543c14 
  543be7:	cmp    r10d,eax
  543bea:	jae    543c14 
  543bec:	cmp    ebp,eax
  543bee:	jae    543c14 
  543bf0:	cmp    ebx,eax
  543bf2:	jae    543c14 
  543bf4:	lea    r14,[rcx+r13*1]
  543bf8:	inc    r14
  543bfb:	inc    rcx
  543bfe:	cmp    r14,0x1
  543c02:	jne    543b50 
  543c08:	mov    rdi,QWORD PTR [rsp+0x8]
  543c0d:	xor    eax,eax
  543c0f:	jmp    543c98 
  543c14:	mov    rsi,QWORD PTR [rsp+0x18]
  543c19:	mov    rax,QWORD PTR [rsi]
  543c1c:	mov    edx,DWORD PTR [rax+0x218]
  543c22:	cmp    r9d,edx
  543c25:	jae    543c6d 
  543c27:	mov    eax,0x1
  543c2c:	cmp    edi,edx
  543c2e:	jae    543c72 
  543c30:	mov    eax,0x2
  543c35:	mov    edi,r15d
  543c38:	cmp    r15d,edx
  543c3b:	jae    543c72 
  543c3d:	mov    eax,0x3
  543c42:	mov    edi,r10d
  543c45:	cmp    r10d,edx
  543c48:	jae    543c72 
  543c4a:	mov    eax,0x4
  543c4f:	mov    edi,ebp
  543c51:	cmp    ebp,edx
  543c53:	jae    543c72 
  543c55:	mov    eax,0x5
  543c5a:	mov    edi,ebx
  543c5c:	cmp    ebx,edx
  543c5e:	jae    543c72 
  543c60:	lea    rdi,[rip+0x145ce1]        # 689948 
  543c67:	call   QWORD PTR [rip+0x14cd4b]        # 6909b8 
  543c6d:	xor    eax,eax
  543c6f:	mov    edi,r9d
  543c72:	mov    rdx,QWORD PTR [rsi+0x8]
  543c76:	mov    rsi,QWORD PTR [rsi+0x10]
  543c7a:	imul   rax,QWORD PTR [rsi]
  543c7e:	add    rax,QWORD PTR [rdx]
  543c81:	add    rax,rcx
  543c84:	mov    rcx,QWORD PTR [rsp+0x8]
  543c89:	mov    DWORD PTR [rcx+0x8],edi
  543c8c:	mov    rdi,rcx
  543c8f:	mov    QWORD PTR [rcx+0x10],rax
  543c93:	mov    eax,0x1
  543c98:	mov    QWORD PTR [rdi],rax
  543c9b:	add    rsp,0x28
  543c9f:	pop    rbx
  543ca0:	pop    r12
  543ca2:	pop    r13
  543ca4:	pop    r14
  543ca6:	pop    r15
  543ca8:	pop    rbp
  543ca9:	ret
  543caa:	lea    rax,[rip+0x145de7]        # 689a98 
  543cb1:	xor    edi,edi
  543cb3:	mov    rsi,r10
  543cb6:	mov    rdx,rcx
  543cb9:	mov    rcx,rax
  543cbc:	call   QWORD PTR [rip+0x14cbb6]        # 690878 
  543cc2:	mov    r11,QWORD PTR [rsp]
  543cc6:	jmp    543cd0 
  543cc8:	mov    r11,r12
  543ccb:	jmp    543cd0 
  543ccd:	mov    r11,r8
  543cd0:	lea    r8,[rip+0x145dd9]        # 689ab0 
  543cd7:	mov    rdi,r11
  543cda:	mov    rsi,rcx
  543cdd:	mov    rdx,rcx
  543ce0:	mov    rcx,r8
  543ce3:	call   QWORD PTR [rip+0x14cb8f]        # 690878 
