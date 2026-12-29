
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000004a8910 :
  4a8910:	push   rbp
  4a8911:	push   r15
  4a8913:	push   r14
  4a8915:	push   r13
  4a8917:	push   r12
  4a8919:	push   rbx
  4a891a:	sub    rsp,0x168
  4a8921:	mov    QWORD PTR [rsp+0x8],r9
  4a8926:	mov    QWORD PTR [rsp+0x18],r8
  4a892b:	mov    DWORD PTR [rsp+0xbc],esi
  4a8932:	mov    QWORD PTR [rsp+0xc0],rdi
  4a893a:	mov    DWORD PTR [rsp+0xc8],0x0
  4a8945:	mov    QWORD PTR [rsp+0xd0],rdi
  4a894d:	mov    DWORD PTR [rsp+0xd8],0x0
  4a8958:	mov    QWORD PTR [rsp+0xe0],rdi
  4a8960:	mov    DWORD PTR [rsp+0xe8],0x0
  4a896b:	mov    QWORD PTR [rsp+0x88],rdi
  4a8973:	mov    QWORD PTR [rsp+0xf0],rdi
  4a897b:	mov    DWORD PTR [rsp+0xf8],0x0
  4a8986:	pxor   xmm0,xmm0
  4a898a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4a8993:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4a899c:	mov    QWORD PTR [rsp+0x40],0x1
  4a89a5:	mov    QWORD PTR [rsp+0x48],0x0
  4a89ae:	mov    QWORD PTR [rsp+0x50],0x1
  4a89b7:	mov    QWORD PTR [rsp+0x58],0x0
  4a89c0:	mov    QWORD PTR [rsp+0x60],0x1
  4a89c9:	mov    QWORD PTR [rsp+0x68],0x0
  4a89d2:	mov    QWORD PTR [rsp+0x70],0x1
  4a89db:	mov    QWORD PTR [rsp+0x78],0x0
  4a89e4:	mov    QWORD PTR [rsp+0x10],rcx
  4a89e9:	shl    rcx,0x4
  4a89ed:	mov    QWORD PTR [rsp+0xa8],rdx
  4a89f5:	add    rcx,rdx
  4a89f8:	mov    QWORD PTR [rsp+0x128],rcx
  4a8a00:	mov    QWORD PTR [rsp+0xa0],0x0
  4a8a0c:	test   BYTE PTR [rsp+0xbc],0x1
  4a8a14:	je     4a8c60 
  4a8a1a:	mov    eax,0x4
  4a8a1f:	xor    esi,esi
  4a8a21:	mov    rbx,QWORD PTR [rsp+0x128]
  4a8a29:	movabs r14,0x8080808080808080
  4a8a33:	mov    r15,QWORD PTR [rsp+0xa8]
  4a8a3b:	mov    r13,QWORD PTR [rsp+0xa0]
  4a8a43:	lea    r8,[rsi*8+0x4]
  4a8a4b:	inc    rsi
  4a8a4e:	neg    rax
  4a8a51:	mov    r12,QWORD PTR [rsp+0x88]
  4a8a59:	nop    DWORD PTR [rax+0x0]
  4a8a60:	cmp    QWORD PTR [rsp+r8*2+0x40],0x0
  4a8a66:	je     4a8a93 
  4a8a68:	add    r8,0x8
  4a8a6c:	lea    rcx,[rax+rsi*1]
  4a8a70:	inc    rcx
  4a8a73:	inc    rsi
  4a8a76:	cmp    rcx,0x1
  4a8a7a:	jne    4a8a60 
  4a8a7c:	jmp    4a8d50 
  4a8a81:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8a90:	inc    r13
  4a8a93:	cmp    r15,rbx
  4a8a96:	je     4a94b5 
  4a8a9c:	mov    rax,r15
  4a8a9f:	add    r15,0x10
  4a8aa3:	mov    rcx,QWORD PTR [rax+0x8]
  4a8aa7:	test   rcx,rcx
  4a8aaa:	je     4a8a90 
  4a8aac:	mov    rdi,QWORD PTR [rax]
  4a8aaf:	cmp    BYTE PTR [rdi],0x0
  4a8ab2:	js     4a8c5b 
  4a8ab8:	mov    rdx,rcx
  4a8abb:	and    rdx,0xffffffffffffffc0
  4a8abf:	lea    r9,[rdi+rdx*1]
  4a8ac3:	test   rdx,rdx
  4a8ac6:	je     4a8b12 
  4a8ac8:	xor    eax,eax
  4a8aca:	nop    WORD PTR [rax+rax*1+0x0]
  4a8ad0:	lea    r10,[rdi+rax*1]
  4a8ad4:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4a8ad9:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4a8adf:	por    xmm1,xmm0
  4a8ae3:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4a8ae9:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4a8aef:	por    xmm2,xmm0
  4a8af3:	por    xmm2,xmm1
  4a8af7:	pmovmskb r11d,xmm2
  4a8afc:	test   r11d,r11d
  4a8aff:	jne    4a8c00 
  4a8b05:	add    rax,0x40
  4a8b09:	add    r10,0x40
  4a8b0d:	cmp    r10,r9
  4a8b10:	jne    4a8ad0 
  4a8b12:	mov    rax,rcx
  4a8b15:	movabs r10,0x7fffffffffffffc0
  4a8b1f:	and    rax,r10
  4a8b22:	add    rax,rdi
  4a8b25:	mov    r10,rcx
  4a8b28:	and    r10,0x38
  4a8b2c:	je     4a8b53 
  4a8b2e:	xor    r11d,r11d
  4a8b31:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8b40:	test   QWORD PTR [rax+r11*1],r14
  4a8b44:	jne    4a8bd7 
  4a8b4a:	add    r11,0x8
  4a8b4e:	cmp    r10,r11
  4a8b51:	jne    4a8b40 
  4a8b53:	mov    r11d,ecx
  4a8b56:	and    r11d,0x7
  4a8b5a:	je     4a8a90 
  4a8b60:	cmp    BYTE PTR [rax+r10*1],0x0
  4a8b65:	js     4a8bd7 
  4a8b67:	cmp    r11d,0x1
  4a8b6b:	je     4a8a90 
  4a8b71:	cmp    BYTE PTR [rax+r10*1+0x1],0x0
  4a8b77:	js     4a8bd7 
  4a8b79:	cmp    r11d,0x2
  4a8b7d:	je     4a8a90 
  4a8b83:	cmp    BYTE PTR [rax+r10*1+0x2],0x0
  4a8b89:	js     4a8bd7 
  4a8b8b:	cmp    r11d,0x3
  4a8b8f:	je     4a8a90 
  4a8b95:	cmp    BYTE PTR [rax+r10*1+0x3],0x0
  4a8b9b:	js     4a8bd7 
  4a8b9d:	cmp    r11d,0x4
  4a8ba1:	je     4a8a90 
  4a8ba7:	cmp    BYTE PTR [rax+r10*1+0x4],0x0
  4a8bad:	js     4a8bd7 
  4a8baf:	cmp    r11d,0x5
  4a8bb3:	je     4a8a90 
  4a8bb9:	cmp    BYTE PTR [rax+r10*1+0x5],0x0
  4a8bbf:	js     4a8bd7 
  4a8bc1:	cmp    r11d,0x6
  4a8bc5:	je     4a8a90 
  4a8bcb:	cmp    BYTE PTR [rax+r10*1+0x6],0x0
  4a8bd1:	jns    4a8a90 
  4a8bd7:	test   rdx,rdx
  4a8bda:	je     4a8beb 
  4a8bdc:	cmp    rdx,rcx
  4a8bdf:	je     4a8beb 
  4a8be1:	cmp    BYTE PTR [r9],0xc0
  4a8be5:	jl     4a9806 
  4a8beb:	and    ecx,0x3f
  4a8bee:	mov    r10,r9
  4a8bf1:	jmp    4a8c1e 
  4a8bf3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8c00:	test   rax,rax
  4a8c03:	je     4a8c1b 
  4a8c05:	cmp    rcx,rax
  4a8c08:	jbe    4a8c15 
  4a8c0a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4a8c0e:	jge    4a8c1b 
  4a8c10:	jmp    4a97bf 
  4a8c15:	jne    4a97bf 
  4a8c1b:	sub    rcx,rax
  4a8c1e:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4a8c2a:	mov    QWORD PTR [rsp+rsi*8+0xf8],r13
  4a8c32:	inc    r13
  4a8c35:	mov    QWORD PTR [rsp+r8*2+0x38],r10
  4a8c3a:	mov    QWORD PTR [rsp+r8*2+0x40],rcx
  4a8c3f:	cmp    rsi,0x5
  4a8c43:	mov    eax,0x4
  4a8c48:	cmovae rax,rsi
  4a8c4c:	cmp    rsi,0x3
  4a8c50:	jbe    4a8a43 
  4a8c56:	jmp    4a8d50 
  4a8c5b:	mov    r10,rdi
  4a8c5e:	jmp    4a8c1e 
  4a8c60:	mov    edx,0x4
  4a8c65:	xor    eax,eax
  4a8c67:	mov    r9,QWORD PTR [rsp+0x128]
  4a8c6f:	mov    r15,QWORD PTR [rsp+0xa8]
  4a8c77:	mov    r13,QWORD PTR [rsp+0xa0]
  4a8c7f:	mov    r12,QWORD PTR [rsp+0x88]
  4a8c87:	lea    rcx,[rax*8+0x4]
  4a8c8f:	inc    rax
  4a8c92:	neg    rdx
  4a8c95:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8ca0:	cmp    QWORD PTR [rsp+rcx*2+0x40],0x0
  4a8ca6:	je     4a8cd0 
  4a8ca8:	add    rcx,0x8
  4a8cac:	lea    rsi,[rdx+rax*1]
  4a8cb0:	inc    rsi
  4a8cb3:	inc    rax
  4a8cb6:	cmp    rsi,0x1
  4a8cba:	jne    4a8ca0 
  4a8cbc:	jmp    4a8d50 
  4a8cc1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8cd0:	cmp    r15,r9
  4a8cd3:	je     4a94b5 
  4a8cd9:	mov    rsi,r13
  4a8cdc:	mov    rdi,r15
  4a8cdf:	nop
  4a8ce0:	mov    rdx,QWORD PTR [rdi+0x8]
  4a8ce4:	test   rdx,rdx
  4a8ce7:	jne    4a8d00 
  4a8ce9:	add    rdi,0x10
  4a8ced:	inc    rsi
  4a8cf0:	cmp    rdi,r9
  4a8cf3:	jne    4a8ce0 
  4a8cf5:	jmp    4a94b5 
  4a8cfa:	nop    WORD PTR [rax+rax*1+0x0]
  4a8d00:	mov    r8,QWORD PTR [rdi]
  4a8d03:	lea    r13,[rsi+0x1]
  4a8d07:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4a8d12:	mov    QWORD PTR [rsp+rax*8+0xf8],rsi
  4a8d1a:	mov    QWORD PTR [rsp+rcx*2+0x38],r8
  4a8d1f:	mov    QWORD PTR [rsp+rcx*2+0x40],rdx
  4a8d24:	cmp    rax,0x5
  4a8d28:	mov    edx,0x4
  4a8d2d:	cmovae rdx,rax
  4a8d31:	lea    r15,[rdi+0x10]
  4a8d35:	cmp    rax,0x3
  4a8d39:	jbe    4a8c87 
  4a8d3f:	inc    rsi
  4a8d42:	add    rdi,0x10
  4a8d46:	mov    r13,rsi
  4a8d49:	mov    r15,rdi
  4a8d4c:	nop    DWORD PTR [rax+0x0]
  4a8d50:	mov    QWORD PTR [rsp+0xa0],r13
  4a8d58:	mov    QWORD PTR [rsp+0xa8],r15
  4a8d60:	mov    rbp,QWORD PTR [rsp+0x40]
  4a8d65:	mov    rcx,QWORD PTR [rsp+0x48]
  4a8d6a:	mov    r13,QWORD PTR [rsp+0x50]
  4a8d6f:	mov    r14,QWORD PTR [rsp+0x58]
  4a8d74:	mov    rbx,QWORD PTR [rsp+0x60]
  4a8d79:	mov    r10,QWORD PTR [rsp+0x68]
  4a8d7e:	mov    rax,QWORD PTR [rsp+0x70]
  4a8d83:	mov    QWORD PTR [rsp+0x130],rax
  4a8d8b:	cmp    rcx,r14
  4a8d8e:	mov    rax,r14
  4a8d91:	cmovb  rax,rcx
  4a8d95:	mov    r11,QWORD PTR [rsp+0x78]
  4a8d9a:	cmp    rax,r10
  4a8d9d:	cmovae rax,r10
  4a8da1:	cmp    rax,r11
  4a8da4:	cmovae rax,r11
  4a8da8:	cmp    rax,0x100
  4a8dae:	mov    r15d,0x100
  4a8db4:	cmovb  r15,rax
  4a8db8:	test   rax,rax
  4a8dbb:	je     4a9010 
  4a8dc1:	mov    QWORD PTR [rsp+0x80],r11
  4a8dc9:	mov    QWORD PTR [rsp+0x30],r10
  4a8dce:	mov    r12,QWORD PTR [rsp+0x88]
  4a8dd6:	mov    rax,QWORD PTR [r12+0x208]
  4a8dde:	mov    r11d,DWORD PTR [r12+0x218]
  4a8de6:	mov    edx,DWORD PTR [rsp+0xc8]
  4a8ded:	mov    esi,DWORD PTR [rsp+0xd8]
  4a8df4:	mov    edi,DWORD PTR [rsp+0xe8]
  4a8dfb:	mov    r9d,DWORD PTR [rsp+0xf8]
  4a8e03:	mov    r10,QWORD PTR [rsp+0x100]
  4a8e0b:	mov    QWORD PTR [rsp],r10
  4a8e0f:	mov    r8,r13
  4a8e12:	mov    r13,QWORD PTR [rsp+0x108]
  4a8e1a:	mov    r10,QWORD PTR [rsp+0x110]
  4a8e22:	mov    QWORD PTR [rsp+0x120],r10
  4a8e2a:	mov    QWORD PTR [rsp+0x160],r15
  4a8e32:	mov    r10,r15
  4a8e35:	neg    r10
  4a8e38:	mov    r15d,0x1
  4a8e3e:	mov    QWORD PTR [rsp+0x98],r8
  4a8e46:	mov    QWORD PTR [rsp+0x90],r8
  4a8e4e:	mov    QWORD PTR [rsp+0x38],rbp
  4a8e53:	mov    QWORD PTR [rsp+0x28],r14
  4a8e58:	mov    QWORD PTR [rsp+0x140],r14
  4a8e60:	mov    QWORD PTR [rsp+0x20],rcx
  4a8e65:	mov    QWORD PTR [rsp+0xb0],rcx
  4a8e6d:	mov    QWORD PTR [rsp+0x138],r13
  4a8e75:	mov    r14,rbp
  4a8e78:	mov    rbp,QWORD PTR [rsp+0x130]
  4a8e80:	jmp    4a8ea4 
  4a8e82:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a8e90:	lea    rcx,[r10+r15*1]
  4a8e94:	inc    rcx
  4a8e97:	inc    r15
  4a8e9a:	cmp    rcx,0x1
  4a8e9e:	je     4a9023 
  4a8ea4:	movzx  ecx,BYTE PTR [r14+r15*1-0x1]
  4a8eaa:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a8eaf:	mov    edx,edx
  4a8eb1:	add    rcx,rax
  4a8eb4:	mov    edx,DWORD PTR [rcx+rdx*4]
  4a8eb7:	mov    rcx,QWORD PTR [rsp+0x98]
  4a8ebf:	movzx  ecx,BYTE PTR [rcx+r15*1-0x1]
  4a8ec5:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a8eca:	mov    esi,esi
  4a8ecc:	add    rcx,rax
  4a8ecf:	mov    esi,DWORD PTR [rcx+rsi*4]
  4a8ed2:	movzx  ecx,BYTE PTR [rbx+r15*1-0x1]
  4a8ed8:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a8edd:	mov    edi,edi
  4a8edf:	add    rcx,rax
  4a8ee2:	mov    edi,DWORD PTR [rcx+rdi*4]
  4a8ee5:	movzx  ecx,BYTE PTR [rbp+r15*1-0x1]
  4a8eeb:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a8ef0:	mov    r8d,r9d
  4a8ef3:	add    rcx,rax
  4a8ef6:	mov    r9d,DWORD PTR [rcx+r8*4]
  4a8efa:	cmp    edx,r11d
  4a8efd:	setae  cl
  4a8f00:	jae    4a8f15 
  4a8f02:	cmp    esi,r11d
  4a8f05:	jae    4a8f15 
  4a8f07:	cmp    edi,r11d
  4a8f0a:	jae    4a8f15 
  4a8f0c:	cmp    r9d,r11d
  4a8f0f:	jb     4a8e90 
  4a8f15:	cmp    edx,r11d
  4a8f18:	jb     4a8f7e 
  4a8f1a:	mov    r13,rbx
  4a8f1d:	mov    rbx,rbp
  4a8f20:	mov    rbp,QWORD PTR [rsp]
  4a8f24:	cmp    rbp,QWORD PTR [rsp+0x10]
  4a8f29:	jae    4a971d 
  4a8f2f:	cmp    rbp,QWORD PTR [rsp+0x8]
  4a8f34:	jae    4a9751 
  4a8f3a:	mov    r8,r10
  4a8f3d:	mov    r10,r14
  4a8f40:	mov    r14,QWORD PTR [rsp+0x18]
  4a8f45:	mov    BYTE PTR [r14+rbp*1],0x1
  4a8f4a:	mov    r14d,0x1
  4a8f50:	mov    QWORD PTR [rsp+0x38],r14
  4a8f55:	mov    QWORD PTR [rsp+0x20],0x0
  4a8f5e:	mov    QWORD PTR [rsp+0xb0],0x0
  4a8f6a:	mov    rbp,rbx
  4a8f6d:	mov    rbx,r13
  4a8f70:	mov    r13,QWORD PTR [rsp+0x138]
  4a8f78:	mov    r14,r10
  4a8f7b:	mov    r10,r8
  4a8f7e:	cmp    esi,r11d
  4a8f81:	jb     4a8fc8 
  4a8f83:	cmp    r13,QWORD PTR [rsp+0x10]
  4a8f88:	jae    4a9733 
  4a8f8e:	cmp    r13,QWORD PTR [rsp+0x8]
  4a8f93:	jae    4a974d 
  4a8f99:	mov    rcx,QWORD PTR [rsp+0x18]
  4a8f9e:	mov    BYTE PTR [rcx+r13*1],0x1
  4a8fa3:	mov    cl,0x1
  4a8fa5:	mov    r8d,0x1
  4a8fab:	mov    QWORD PTR [rsp+0x90],r8
  4a8fb3:	mov    QWORD PTR [rsp+0x28],0x0
  4a8fbc:	mov    QWORD PTR [rsp+0x140],0x0
  4a8fc8:	cmp    edi,r11d
  4a8fcb:	jae    4a9060 
  4a8fd1:	cmp    r9d,r11d
  4a8fd4:	jae    4a90df 
  4a8fda:	test   cl,cl
  4a8fdc:	je     4a8e90 
  4a8fe2:	mov    r13,QWORD PTR [rsp+0x90]
  4a8fea:	mov    r10,QWORD PTR [rsp+0x30]
  4a8fef:	mov    r14,QWORD PTR [rsp+0x28]
  4a8ff4:	mov    r8,QWORD PTR [rsp+0x38]
  4a8ff9:	mov    rcx,QWORD PTR [rsp+0x20]
  4a8ffe:	jmp    4a90c1 
  4a9003:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a9010:	mov    r8,rbp
  4a9013:	xor    r15d,r15d
  4a9016:	mov    rbp,QWORD PTR [rsp+0x130]
  4a901e:	jmp    4a9318 
  4a9023:	mov    rax,QWORD PTR [rsp+0x90]
  4a902b:	mov    r8,QWORD PTR [rsp+0x38]
  4a9030:	mov    QWORD PTR [rsp+0x40],r8
  4a9035:	mov    rcx,QWORD PTR [rsp+0x20]
  4a903a:	mov    QWORD PTR [rsp+0x48],rcx
  4a903f:	mov    r13,rax
  4a9042:	mov    QWORD PTR [rsp+0x50],rax
  4a9047:	mov    r14,QWORD PTR [rsp+0x28]
  4a904c:	mov    QWORD PTR [rsp+0x58],r14
  4a9051:	mov    r15,QWORD PTR [rsp+0x160]
  4a9059:	mov    r10,QWORD PTR [rsp+0x30]
  4a905e:	jmp    4a90d5 
  4a9060:	mov    r13,QWORD PTR [rsp+0x90]
  4a9068:	mov    r10,QWORD PTR [rsp+0x120]
  4a9070:	cmp    r10,QWORD PTR [rsp+0x10]
  4a9075:	jae    4a97d2 
  4a907b:	cmp    r10,QWORD PTR [rsp+0x8]
  4a9080:	mov    r14,QWORD PTR [rsp+0x28]
  4a9085:	mov    r8,QWORD PTR [rsp+0x38]
  4a908a:	mov    rcx,QWORD PTR [rsp+0x20]
  4a908f:	jae    4a97ec 
  4a9095:	mov    rax,QWORD PTR [rsp+0x18]
  4a909a:	mov    BYTE PTR [rax+r10*1],0x1
  4a909f:	mov    QWORD PTR [rsp+0x60],0x1
  4a90a8:	mov    QWORD PTR [rsp+0x68],0x0
  4a90b1:	mov    ebx,0x1
  4a90b6:	mov    r10d,0x0
  4a90bc:	cmp    r9d,r11d
  4a90bf:	jae    4a90fb 
  4a90c1:	mov    QWORD PTR [rsp+0x40],r8
  4a90c6:	mov    QWORD PTR [rsp+0x48],rcx
  4a90cb:	mov    QWORD PTR [rsp+0x50],r13
  4a90d0:	mov    QWORD PTR [rsp+0x58],r14
  4a90d5:	mov    r11,QWORD PTR [rsp+0x80]
  4a90dd:	jmp    4a915a 
  4a90df:	mov    r13,QWORD PTR [rsp+0x90]
  4a90e7:	mov    r10,QWORD PTR [rsp+0x30]
  4a90ec:	mov    r14,QWORD PTR [rsp+0x28]
  4a90f1:	mov    r8,QWORD PTR [rsp+0x38]
  4a90f6:	mov    rcx,QWORD PTR [rsp+0x20]
  4a90fb:	mov    QWORD PTR [rsp+0x40],r8
  4a9100:	mov    QWORD PTR [rsp+0x48],rcx
  4a9105:	mov    QWORD PTR [rsp+0x50],r13
  4a910a:	mov    QWORD PTR [rsp+0x58],r14
  4a910f:	mov    rax,QWORD PTR [rsp+0x118]
  4a9117:	cmp    rax,QWORD PTR [rsp+0x10]
  4a911c:	jae    4a978b 
  4a9122:	cmp    rax,QWORD PTR [rsp+0x8]
  4a9127:	jae    4a97a5 
  4a912d:	mov    rcx,QWORD PTR [rsp+0x18]
  4a9132:	mov    BYTE PTR [rcx+rax*1],0x1
  4a9136:	mov    QWORD PTR [rsp+0x70],0x1
  4a913f:	mov    QWORD PTR [rsp+0x78],0x0
  4a9148:	mov    ebp,0x1
  4a914d:	xor    r11d,r11d
  4a9150:	mov    r14,QWORD PTR [rsp+0x28]
  4a9155:	mov    rcx,QWORD PTR [rsp+0x20]
  4a915a:	mov    DWORD PTR [rsp+0xc8],edx
  4a9161:	mov    DWORD PTR [rsp+0xd8],esi
  4a9168:	mov    DWORD PTR [rsp+0xe8],edi
  4a916f:	mov    DWORD PTR [rsp+0xf8],r9d
  4a9177:	cmp    r15,0x100
  4a917e:	jne    4a9310 
  4a9184:	mov    QWORD PTR [rsp+0x20],rcx
  4a9189:	mov    rdx,QWORD PTR [r12+0x2b0]
  4a9191:	add    rdx,QWORD PTR [r12+0x270]
  4a9199:	mov    r15d,0x100
  4a919f:	cmp    rdx,0x20
  4a91a3:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a91ab:	ja     4a9318 
  4a91b1:	shl    rdx,0x6
  4a91b5:	cmp    rdx,0x201
  4a91bc:	mov    eax,0x200
  4a91c1:	cmovb  rdx,rax
  4a91c5:	cmp    rcx,rdx
  4a91c8:	mov    rax,QWORD PTR [rsp+0x140]
  4a91d0:	mov    QWORD PTR [rsp+0x80],r11
  4a91d8:	mov    QWORD PTR [rsp+0x98],rdx
  4a91e0:	jb     4a9260 
  4a91e2:	mov    QWORD PTR [rsp+0x30],r10
  4a91e7:	lea    rdi,[rsp+0x148]
  4a91ef:	mov    rsi,r12
  4a91f2:	mov    rdx,r8
  4a91f5:	call   5e7c90 
  4a91fa:	cmp    DWORD PTR [rsp+0x148],0x1
  4a9202:	jne    4a9227 
  4a9204:	mov    rdx,QWORD PTR [rsp]
  4a9208:	cmp    rdx,QWORD PTR [rsp+0x10]
  4a920d:	jae    4a984e 
  4a9213:	cmp    rdx,QWORD PTR [rsp+0x8]
  4a9218:	jae    4a9751 
  4a921e:	mov    rax,QWORD PTR [rsp+0x18]
  4a9223:	mov    BYTE PTR [rax+rdx*1],0x1
  4a9227:	mov    QWORD PTR [rsp+0x40],0x1
  4a9230:	mov    QWORD PTR [rsp+0x48],0x0
  4a9239:	mov    r8d,0x1
  4a923f:	mov    QWORD PTR [rsp+0x20],0x0
  4a9248:	mov    rax,r14
  4a924b:	mov    r10,QWORD PTR [rsp+0x30]
  4a9250:	mov    r11,QWORD PTR [rsp+0x80]
  4a9258:	mov    rdx,QWORD PTR [rsp+0x98]
  4a9260:	cmp    rax,rdx
  4a9263:	jb     4a92eb 
  4a9269:	mov    QWORD PTR [rsp+0x38],r8
  4a926e:	lea    rdi,[rsp+0x148]
  4a9276:	mov    rsi,r12
  4a9279:	mov    rdx,r13
  4a927c:	mov    rcx,rax
  4a927f:	mov    r13,r10
  4a9282:	call   5e7c90 
  4a9287:	mov    r10,r13
  4a928a:	cmp    DWORD PTR [rsp+0x148],0x1
  4a9292:	jne    4a92bb 
  4a9294:	mov    rcx,QWORD PTR [rsp+0x138]
  4a929c:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a92a1:	jae    4a9830 
  4a92a7:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a92ac:	jae    4a9816 
  4a92b2:	mov    rax,QWORD PTR [rsp+0x18]
  4a92b7:	mov    BYTE PTR [rax+rcx*1],0x1
  4a92bb:	mov    QWORD PTR [rsp+0x50],0x1
  4a92c4:	mov    QWORD PTR [rsp+0x58],0x0
  4a92cd:	mov    r13d,0x1
  4a92d3:	xor    r14d,r14d
  4a92d6:	mov    r11,QWORD PTR [rsp+0x80]
  4a92de:	mov    r8,QWORD PTR [rsp+0x38]
  4a92e3:	mov    rdx,QWORD PTR [rsp+0x98]
  4a92eb:	cmp    r10,rdx
  4a92ee:	mov    QWORD PTR [rsp+0x28],r14
  4a92f3:	jae    4a93a2 
  4a92f9:	mov    rcx,QWORD PTR [rsp+0x20]
  4a92fe:	cmp    r11,rdx
  4a9301:	jb     4a9318 
  4a9303:	jmp    4a942f 
  4a9308:	nop    DWORD PTR [rax+rax*1+0x0]
  4a9310:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a9318:	test   rcx,rcx
  4a931b:	je     4a9336 
  4a931d:	mov    rax,rcx
  4a9320:	sub    rax,r15
  4a9323:	jb     4a9707 
  4a9329:	add    r8,r15
  4a932c:	mov    QWORD PTR [rsp+0x40],r8
  4a9331:	mov    QWORD PTR [rsp+0x48],rax
  4a9336:	test   r14,r14
  4a9339:	je     4a9357 
  4a933b:	mov    rax,r14
  4a933e:	mov    rcx,r14
  4a9341:	sub    rax,r15
  4a9344:	jb     4a9707 
  4a934a:	add    r13,r15
  4a934d:	mov    QWORD PTR [rsp+0x50],r13
  4a9352:	mov    QWORD PTR [rsp+0x58],rax
  4a9357:	test   r10,r10
  4a935a:	je     4a9378 
  4a935c:	mov    rax,r10
  4a935f:	mov    rcx,r10
  4a9362:	sub    rax,r15
  4a9365:	jb     4a9707 
  4a936b:	add    rbx,r15
  4a936e:	mov    QWORD PTR [rsp+0x60],rbx
  4a9373:	mov    QWORD PTR [rsp+0x68],rax
  4a9378:	test   r11,r11
  4a937b:	je     4a8a0c 
  4a9381:	mov    rax,r11
  4a9384:	mov    rcx,r11
  4a9387:	sub    rax,r15
  4a938a:	jb     4a9707 
  4a9390:	add    rbp,r15
  4a9393:	mov    QWORD PTR [rsp+0x70],rbp
  4a9398:	mov    QWORD PTR [rsp+0x78],rax
  4a939d:	jmp    4a8a0c 
  4a93a2:	mov    r12,rdx
  4a93a5:	lea    rdi,[rsp+0x148]
  4a93ad:	mov    rsi,QWORD PTR [rsp+0x88]
  4a93b5:	mov    rdx,rbx
  4a93b8:	mov    rcx,r10
  4a93bb:	mov    rbx,r8
  4a93be:	call   5e7c90 
  4a93c3:	mov    r8,rbx
  4a93c6:	mov    r11,QWORD PTR [rsp+0x80]
  4a93ce:	cmp    DWORD PTR [rsp+0x148],0x1
  4a93d6:	jne    4a93ff 
  4a93d8:	mov    rcx,QWORD PTR [rsp+0x120]
  4a93e0:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a93e5:	jae    4a9830 
  4a93eb:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a93f0:	jae    4a9816 
  4a93f6:	mov    rax,QWORD PTR [rsp+0x18]
  4a93fb:	mov    BYTE PTR [rax+rcx*1],0x1
  4a93ff:	mov    QWORD PTR [rsp+0x60],0x1
  4a9408:	mov    QWORD PTR [rsp+0x68],0x0
  4a9411:	mov    ebx,0x1
  4a9416:	xor    r10d,r10d
  4a9419:	mov    r14,QWORD PTR [rsp+0x28]
  4a941e:	mov    rcx,QWORD PTR [rsp+0x20]
  4a9423:	mov    rdx,r12
  4a9426:	cmp    r11,rdx
  4a9429:	jb     4a9318 
  4a942f:	mov    QWORD PTR [rsp+0x30],r10
  4a9434:	mov    r12,QWORD PTR [rsp+0x118]
  4a943c:	lea    rdi,[rsp+0x148]
  4a9444:	mov    rsi,QWORD PTR [rsp+0x88]
  4a944c:	mov    rdx,rbp
  4a944f:	mov    rcx,r11
  4a9452:	mov    rbp,r8
  4a9455:	call   5e7c90 
  4a945a:	mov    rcx,QWORD PTR [rsp+0x20]
  4a945f:	mov    r8,rbp
  4a9462:	mov    r14,QWORD PTR [rsp+0x28]
  4a9467:	cmp    DWORD PTR [rsp+0x148],0x1
  4a946f:	jne    4a9491 
  4a9471:	cmp    r12,QWORD PTR [rsp+0x10]
  4a9476:	jae    4a984a 
  4a947c:	cmp    r12,QWORD PTR [rsp+0x8]
  4a9481:	jae    4a9864 
  4a9487:	mov    rax,QWORD PTR [rsp+0x18]
  4a948c:	mov    BYTE PTR [rax+r12*1],0x1
  4a9491:	mov    QWORD PTR [rsp+0x70],0x1
  4a949a:	mov    QWORD PTR [rsp+0x78],0x0
  4a94a3:	mov    ebp,0x1
  4a94a8:	xor    r11d,r11d
  4a94ab:	mov    r10,QWORD PTR [rsp+0x30]
  4a94b0:	jmp    4a9318 
  4a94b5:	lea    rsi,[rsp+0xc0]
  4a94bd:	lea    rdx,[rsp+0x40]
  4a94c2:	mov    rdi,r12
  4a94c5:	call   60f320 
  4a94ca:	mov    r8,QWORD PTR [rsp+0xd0]
  4a94d2:	mov    r9d,DWORD PTR [rsp+0xd8]
  4a94da:	mov    rdx,QWORD PTR [rsp+0xe0]
  4a94e2:	mov    esi,DWORD PTR [rsp+0xe8]
  4a94e9:	mov    rax,QWORD PTR [rsp+0xf0]
  4a94f1:	mov    ecx,DWORD PTR [rsp+0xf8]
  4a94f8:	mov    rdi,QWORD PTR [rsp+0x48]
  4a94fd:	test   rdi,rdi
  4a9500:	je     4a957c 
  4a9502:	mov    r10,QWORD PTR [rsp+0xc0]
  4a950a:	mov    r11,QWORD PTR [rsp+0x40]
  4a950f:	mov    r14d,DWORD PTR [rsp+0xc8]
  4a9517:	mov    rbx,QWORD PTR [r10+0x208]
  4a951e:	mov    ebp,DWORD PTR [r12+0x218]
  4a9526:	xor    r15d,r15d
  4a9529:	nop    DWORD PTR [rax+0x0]
  4a9530:	movzx  r13d,BYTE PTR [r11+r15*1]
  4a9535:	movzx  r13d,WORD PTR [r10+r13*2]
  4a953a:	add    r13,rbx
  4a953d:	mov    r14d,r14d
  4a9540:	mov    r14d,DWORD PTR [r13+r14*4+0x0]
  4a9545:	cmp    r14d,ebp
  4a9548:	jae    4a9554 
  4a954a:	inc    r15
  4a954d:	cmp    rdi,r15
  4a9550:	jne    4a9530 
  4a9552:	jmp    4a957c 
  4a9554:	mov    rdi,QWORD PTR [rsp+0x100]
  4a955c:	cmp    rdi,QWORD PTR [rsp+0x10]
  4a9561:	jae    4a9767 
  4a9567:	cmp    rdi,QWORD PTR [rsp+0x8]
  4a956c:	jae    4a9779 
  4a9572:	mov    r10,QWORD PTR [rsp+0x18]
  4a9577:	mov    BYTE PTR [r10+rdi*1],0x1
  4a957c:	mov    rdi,QWORD PTR [rsp+0x58]
  4a9581:	test   rdi,rdi
  4a9584:	mov    r13,QWORD PTR [rsp+0x8]
  4a9589:	mov    rbp,QWORD PTR [rsp+0x10]
  4a958e:	je     4a95d1 
  4a9590:	mov    r10,QWORD PTR [rsp+0x50]
  4a9595:	mov    r11,QWORD PTR [r8+0x208]
  4a959c:	mov    ebx,DWORD PTR [r12+0x218]
  4a95a4:	xor    r14d,r14d
  4a95a7:	nop    WORD PTR [rax+rax*1+0x0]
  4a95b0:	movzx  r15d,BYTE PTR [r10+r14*1]
  4a95b5:	movzx  r15d,WORD PTR [r8+r15*2]
  4a95ba:	add    r15,r11
  4a95bd:	mov    r9d,r9d
  4a95c0:	mov    r9d,DWORD PTR [r15+r9*4]
  4a95c4:	cmp    r9d,ebx
  4a95c7:	jae    4a95dd 
  4a95c9:	inc    r14
  4a95cc:	cmp    rdi,r14
  4a95cf:	jne    4a95b0 
  4a95d1:	mov    rdi,QWORD PTR [rsp+0x68]
  4a95d6:	test   rdi,rdi
  4a95d9:	jne    4a960b 
  4a95db:	jmp    4a964e 
  4a95dd:	mov    rdi,QWORD PTR [rsp+0x108]
  4a95e5:	cmp    rdi,rbp
  4a95e8:	jae    4a9767 
  4a95ee:	cmp    rdi,r13
  4a95f1:	jae    4a9779 
  4a95f7:	mov    r8,QWORD PTR [rsp+0x18]
  4a95fc:	mov    BYTE PTR [r8+rdi*1],0x1
  4a9601:	mov    rdi,QWORD PTR [rsp+0x68]
  4a9606:	test   rdi,rdi
  4a9609:	je     4a964e 
  4a960b:	mov    r8,QWORD PTR [rsp+0x60]
  4a9610:	mov    r9,QWORD PTR [rdx+0x208]
  4a9617:	mov    r10d,DWORD PTR [r12+0x218]
  4a961f:	xor    r11d,r11d
  4a9622:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a9630:	movzx  ebx,BYTE PTR [r8+r11*1]
  4a9635:	movzx  ebx,WORD PTR [rdx+rbx*2]
  4a9639:	add    rbx,r9
  4a963c:	mov    esi,esi
  4a963e:	mov    esi,DWORD PTR [rbx+rsi*4]
  4a9641:	cmp    esi,r10d
  4a9644:	jae    4a965d 
  4a9646:	inc    r11
  4a9649:	cmp    rdi,r11
  4a964c:	jne    4a9630 
  4a964e:	mov    rdx,QWORD PTR [rsp+0x78]
  4a9653:	test   rdx,rdx
  4a9656:	jne    4a968a 
  4a9658:	jmp    4a96f5 
  4a965d:	mov    rdi,QWORD PTR [rsp+0x110]
  4a9665:	cmp    rdi,rbp
  4a9668:	jae    4a9767 
  4a966e:	cmp    rdi,r13
  4a9671:	jae    4a9779 
  4a9677:	mov    rdx,QWORD PTR [rsp+0x18]
  4a967c:	mov    BYTE PTR [rdx+rdi*1],0x1
  4a9680:	mov    rdx,QWORD PTR [rsp+0x78]
  4a9685:	test   rdx,rdx
  4a9688:	je     4a96f5 
  4a968a:	mov    rsi,QWORD PTR [rsp+0x70]
  4a968f:	mov    rdi,QWORD PTR [rax+0x208]
  4a9696:	mov    r8d,DWORD PTR [r12+0x218]
  4a969e:	xor    r9d,r9d
  4a96a1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a96b0:	movzx  r10d,BYTE PTR [rsi+r9*1]
  4a96b5:	movzx  r10d,WORD PTR [rax+r10*2]
  4a96ba:	add    r10,rdi
  4a96bd:	mov    ecx,ecx
  4a96bf:	mov    ecx,DWORD PTR [r10+rcx*4]
  4a96c3:	cmp    ecx,r8d
  4a96c6:	jae    4a96d2 
  4a96c8:	inc    r9
  4a96cb:	cmp    rdx,r9
  4a96ce:	jne    4a96b0 
  4a96d0:	jmp    4a96f5 
  4a96d2:	mov    rdi,QWORD PTR [rsp+0x118]
  4a96da:	cmp    rdi,rbp
  4a96dd:	jae    4a9767 
  4a96e3:	cmp    rdi,r13
  4a96e6:	jae    4a9779 
  4a96ec:	mov    rax,QWORD PTR [rsp+0x18]
  4a96f1:	mov    BYTE PTR [rax+rdi*1],0x1
  4a96f5:	add    rsp,0x168
  4a96fc:	pop    rbx
  4a96fd:	pop    r12
  4a96ff:	pop    r13
  4a9701:	pop    r14
  4a9703:	pop    r15
  4a9705:	pop    rbp
  4a9706:	ret
  4a9707:	mov    rdx,rcx
  4a970a:	lea    rcx,[rip+0x1ed3a7]        # 696ab8 
  4a9711:	mov    rdi,r15
  4a9714:	mov    rsi,rdx
  4a9717:	call   QWORD PTR [rip+0x1f66eb]        # 69fe08 
  4a971d:	lea    rdx,[rip+0x1ef6c4]        # 698de8 
  4a9724:	mov    rdi,QWORD PTR [rsp]
  4a9728:	mov    rsi,QWORD PTR [rsp+0x10]
  4a972d:	call   QWORD PTR [rip+0x1f669d]        # 69fdd0 
  4a9733:	mov    QWORD PTR [rsp],r13
  4a9737:	lea    rdx,[rip+0x1ef6aa]        # 698de8 
  4a973e:	mov    rdi,QWORD PTR [rsp]
  4a9742:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9747:	call   QWORD PTR [rip+0x1f6683]        # 69fdd0 
  4a974d:	mov    QWORD PTR [rsp],r13
  4a9751:	lea    rdx,[rip+0x1f01a0]        # 6998f8 
  4a9758:	mov    rdi,QWORD PTR [rsp]
  4a975c:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9761:	call   QWORD PTR [rip+0x1f6669]        # 69fdd0 
  4a9767:	lea    rdx,[rip+0x1ef67a]        # 698de8 
  4a976e:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9773:	call   QWORD PTR [rip+0x1f6657]        # 69fdd0 
  4a9779:	lea    rdx,[rip+0x1f0178]        # 6998f8 
  4a9780:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9785:	call   QWORD PTR [rip+0x1f6645]        # 69fdd0 
  4a978b:	mov    QWORD PTR [rsp],rax
  4a978f:	lea    rdx,[rip+0x1ef652]        # 698de8 
  4a9796:	mov    rdi,QWORD PTR [rsp]
  4a979a:	mov    rsi,QWORD PTR [rsp+0x10]
  4a979f:	call   QWORD PTR [rip+0x1f662b]        # 69fdd0 
  4a97a5:	mov    QWORD PTR [rsp],rax
  4a97a9:	lea    rdx,[rip+0x1f0148]        # 6998f8 
  4a97b0:	mov    rdi,QWORD PTR [rsp]
  4a97b4:	mov    rsi,QWORD PTR [rsp+0x8]
  4a97b9:	call   QWORD PTR [rip+0x1f6611]        # 69fdd0 
  4a97bf:	lea    r8,[rip+0x1f27d2]        # 69bf98 
  4a97c6:	mov    rsi,rcx
  4a97c9:	mov    rdx,rax
  4a97cc:	call   QWORD PTR [rip+0x1f6796]        # 69ff68 
  4a97d2:	mov    QWORD PTR [rsp],r10
  4a97d6:	lea    rdx,[rip+0x1ef60b]        # 698de8 
  4a97dd:	mov    rdi,QWORD PTR [rsp]
  4a97e1:	mov    rsi,QWORD PTR [rsp+0x10]
  4a97e6:	call   QWORD PTR [rip+0x1f65e4]        # 69fdd0 
  4a97ec:	mov    QWORD PTR [rsp],r10
  4a97f0:	lea    rdx,[rip+0x1f0101]        # 6998f8 
  4a97f7:	mov    rdi,QWORD PTR [rsp]
  4a97fb:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9800:	call   QWORD PTR [rip+0x1f65ca]        # 69fdd0 
  4a9806:	lea    r8,[rip+0x1f27a3]        # 69bfb0 
  4a980d:	mov    rsi,rcx
  4a9810:	call   QWORD PTR [rip+0x1f6752]        # 69ff68 
  4a9816:	mov    QWORD PTR [rsp],rcx
  4a981a:	lea    rdx,[rip+0x1f00d7]        # 6998f8 
  4a9821:	mov    rdi,QWORD PTR [rsp]
  4a9825:	mov    rsi,QWORD PTR [rsp+0x8]
  4a982a:	call   QWORD PTR [rip+0x1f65a0]        # 69fdd0 
  4a9830:	mov    QWORD PTR [rsp],rcx
  4a9834:	lea    rdx,[rip+0x1ed265]        # 696aa0 
  4a983b:	mov    rdi,QWORD PTR [rsp]
  4a983f:	mov    rsi,QWORD PTR [rsp+0x10]
  4a9844:	call   QWORD PTR [rip+0x1f6586]        # 69fdd0 
  4a984a:	mov    QWORD PTR [rsp],r12
  4a984e:	lea    rdx,[rip+0x1ed24b]        # 696aa0 
  4a9855:	mov    rdi,QWORD PTR [rsp]
  4a9859:	mov    rsi,QWORD PTR [rsp+0x10]
  4a985e:	call   QWORD PTR [rip+0x1f656c]        # 69fdd0 
  4a9864:	mov    QWORD PTR [rsp],r12
  4a9868:	lea    rdx,[rip+0x1f0089]        # 6998f8 
  4a986f:	mov    rdi,QWORD PTR [rsp]
  4a9873:	mov    rsi,QWORD PTR [rsp+0x8]
  4a9878:	call   QWORD PTR [rip+0x1f6552]        # 69fdd0 
